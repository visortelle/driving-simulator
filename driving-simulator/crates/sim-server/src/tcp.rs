//! A TCP transport for loopback use: the same encoded messages as the in-memory channel, each framed by its
//! length (u32, little-endian). The server side pumps the socket into the channel-based server loop, so both
//! transports share one loop. Bind it to 127.0.0.1 only: there is no authentication.

use sim_core::Sim;
use sim_protocol::{ClientMessage, ServerMessage};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc;

use crate::{Connection, ConnectionError, Pacing};

/// The largest frame accepted (64 MiB), so a damaged length cannot make a side allocate without bound.
const MAX_FRAME: u32 = 64 << 20;

pub fn write_frame(writer: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    let length = u32::try_from(bytes.len())
        .ok()
        .filter(|&length| length <= MAX_FRAME);
    let length =
        length.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "message too large"))?;
    writer.write_all(&length.to_le_bytes())?;
    writer.write_all(bytes)?;
    writer.flush()
}

pub fn read_frame(reader: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut length = [0u8; 4];
    reader.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length);
    if length > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("frame of {length} bytes refused"),
        ));
    }
    let mut bytes = vec![0u8; length as usize];
    reader.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Accepts one client on `listener` and serves it until it disconnects, or until a reply cannot be sent.
pub fn serve_one(listener: TcpListener, sim: Sim, pacing: Pacing) -> io::Result<()> {
    let (stream, _) = listener.accept()?;
    stream.set_nodelay(true)?;
    let (to_loop, inbox) = mpsc::channel::<Vec<u8>>();
    let (outbox, from_loop) = mpsc::channel::<Vec<u8>>();
    let mut reader = BufReader::new(stream.try_clone()?);
    let writer_socket = stream.try_clone()?;
    let mut writer = BufWriter::new(stream.try_clone()?);
    std::thread::scope(|scope| {
        // Ends at the client's end of stream, or when the connection is shut down below; either closes the
        // inbox, which ends the server loop.
        scope.spawn(move || {
            while let Ok(bytes) = read_frame(&mut reader) {
                if to_loop.send(bytes).is_err() {
                    break;
                }
            }
        });
        // Ends when the server loop ends and drops the outbox, after sending what is left in it. A reply that
        // cannot be sent (too large, or the socket broken) means the client would wait for it forever: close
        // the connection instead.
        let sender = scope.spawn(move || {
            for bytes in from_loop {
                if write_frame(&mut writer, &bytes).is_err() {
                    let _ = writer_socket.shutdown(Shutdown::Both);
                    break;
                }
            }
        });
        crate::serve(sim, pacing, inbox, outbox);
        // However the loop ended, once its last replies are out the client learns it, and the reader stops.
        let _ = sender.join();
        let _ = stream.shutdown(Shutdown::Both);
    });
    Ok(())
}

/// The client's end of a TCP connection.
pub struct TcpClient {
    reader: BufReader<TcpStream>,
    writer: BufWriter<TcpStream>,
}

impl TcpClient {
    pub fn connect(address: SocketAddr) -> io::Result<TcpClient> {
        let stream = TcpStream::connect(address)?;
        stream.set_nodelay(true)?;
        Ok(TcpClient {
            reader: BufReader::new(stream.try_clone()?),
            writer: BufWriter::new(stream),
        })
    }
}

impl Connection for TcpClient {
    fn send(&mut self, message: &ClientMessage) -> Result<(), ConnectionError> {
        write_frame(&mut self.writer, &sim_protocol::encode(message))
            .map_err(|_| ConnectionError::Closed)
    }

    fn recv(&mut self) -> Result<ServerMessage, ConnectionError> {
        let bytes = read_frame(&mut self.reader).map_err(|_| ConnectionError::Closed)?;
        sim_protocol::decode(&bytes).map_err(ConnectionError::Decode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip_and_oversized_lengths_are_refused() {
        let mut wire = Vec::new();
        write_frame(&mut wire, b"first").unwrap();
        write_frame(&mut wire, b"").unwrap();
        let mut reader = wire.as_slice();
        assert_eq!(read_frame(&mut reader).unwrap(), b"first");
        assert_eq!(read_frame(&mut reader).unwrap(), b"");
        assert!(read_frame(&mut reader).is_err(), "end of stream");

        let mut huge = (MAX_FRAME + 1).to_le_bytes().to_vec();
        huge.extend_from_slice(b"....");
        assert_eq!(
            read_frame(&mut huge.as_slice()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let mut cut = 10u32.to_le_bytes().to_vec();
        cut.extend_from_slice(b"short");
        assert!(read_frame(&mut cut.as_slice()).is_err());
    }

    /// T-2181: the file of a recording within the bound fits one frame, whatever its inputs are. The bound counts
    /// an input as the 24 bytes it takes in memory, while on the wire one takes a little more, so the worst case
    /// is a recording that is nothing but inputs. A mebibyte is left for the header and the key frames' tags. A
    /// recording over the bound, one whose newest key frame alone is larger (`Recorder::within`), has no such
    /// promise: past the frame limit its file is a reply that cannot be sent (the test below).
    #[test]
    fn the_file_of_a_recording_within_the_bound_fits_one_frame_whatever_its_inputs() {
        use sim_core::{Input, Lever, Look, PEDAL_FULL, Presses};
        // Every field at its largest. Postcard writes each whole number as a varint, and the two enums have 11
        // and 6 variants, so each of those takes one byte.
        let largest = Input {
            throttle: PEDAL_FULL,
            brake: PEDAL_FULL,
            clutch: PEDAL_FULL,
            steer: i16::MIN,
            steer_from_wheel: true,
            handbrake: true,
            horn: true,
            starter: true,
            lever: Lever::Reverse,
            tipping_up: true,
            tipping_down: true,
            look: Look::RightShoulder,
            presses: Presses(u32::MAX),
            reset: true,
        };
        let on_the_wire = postcard::to_stdvec(&largest).unwrap().len();
        let inputs = crate::RECORDING_BYTES / size_of::<Input>();
        let file = inputs * on_the_wire + (1 << 20);
        assert!(
            file <= MAX_FRAME as usize,
            "{inputs} inputs of {on_the_wire} bytes take {file} bytes, over the frame limit {MAX_FRAME}"
        );
    }

    /// The sedan, driving freely, judged by the default rules.
    fn free_driving() -> sim_core::SimConfig {
        sim_core::SimConfig {
            vehicle: sim_core::VehicleParams::from_toml(include_str!(
                "../../../data/vehicles/sedan.toml"
            ))
            .unwrap(),
            exercise: sim_core::Exercise::from_toml(include_str!(
                "../../../data/exercises/free.toml"
            ))
            .unwrap(),
            rules: sim_core::Rules::from_toml(include_str!(
                "../../../data/rules/presets/default.toml"
            ))
            .unwrap(),
            world: None,
        }
    }

    /// A reply the server cannot send (here a welcome over the frame limit, from a 64 MiB vehicle name) must
    /// close the connection and end the server, not leave both sides waiting for each other.
    #[test]
    fn a_reply_that_cannot_be_sent_closes_the_connection_and_ends_the_server() {
        use std::time::Duration;
        let mut config = free_driving();
        config.vehicle.name = "x".repeat(MAX_FRAME as usize + 1);
        let sim = Sim::new(config, 1).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (ended, server_ended) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = serve_one(listener, sim, Pacing::Lockstep);
            let _ = ended.send(());
        });

        let stream = TcpStream::connect(address).unwrap();
        // Only a bound for a regression, which would otherwise hang the test run; the answer is immediate.
        stream
            .set_read_timeout(Some(Duration::from_secs(20)))
            .unwrap();
        let hello = ClientMessage::Hello {
            protocol_version: sim_protocol::PROTOCOL_VERSION,
            build_id: "t".into(),
        };
        write_frame(
            &mut BufWriter::new(stream.try_clone().unwrap()),
            &sim_protocol::encode(&hello),
        )
        .unwrap();
        let error = read_frame(&mut BufReader::new(stream)).unwrap_err();
        assert_eq!(
            error.kind(),
            io::ErrorKind::UnexpectedEof,
            "expected the connection closed, got {error}"
        );
        assert!(
            server_ended.recv_timeout(Duration::from_secs(20)).is_ok(),
            "the server did not end"
        );
    }

    /// A client that sends its last requests and stops sending still gets every reply before the end of stream.
    #[test]
    fn replies_to_the_last_requests_arrive_before_the_connection_closes() {
        use sim_protocol::Control;
        use std::time::Duration;
        let sim = Sim::new(free_driving(), 1).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || serve_one(listener, sim, Pacing::Lockstep));

        let stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(20)))
            .unwrap();
        let mut writer = BufWriter::new(stream.try_clone().unwrap());
        let hello = ClientMessage::Hello {
            protocol_version: sim_protocol::PROTOCOL_VERSION,
            build_id: "t".into(),
        };
        write_frame(&mut writer, &sim_protocol::encode(&hello)).unwrap();
        write_frame(
            &mut writer,
            &sim_protocol::encode(&ClientMessage::Control(Control::Snapshot)),
        )
        .unwrap();
        stream.shutdown(Shutdown::Write).unwrap();

        let mut reader = BufReader::new(stream);
        let mut replies = Vec::new();
        while let Ok(bytes) = read_frame(&mut reader) {
            replies.push(sim_protocol::decode::<ServerMessage>(&bytes).unwrap());
        }
        assert!(
            matches!(
                replies.as_slice(),
                [ServerMessage::Welcome(_), ServerMessage::Snapshot { .. }]
            ),
            "{replies:?}"
        );
        server.join().unwrap().unwrap();
    }
}
