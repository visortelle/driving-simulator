# The streets of a road network, drawn from the network the simulation drives on (read through the SimBridge):
# carriageways, lane lines, kerbs and pavements, stop and give-way lines, zebra crossings, signal heads whose lamps
# show their group's light, signs as panels with pictograms drawn here (no copied artwork), and box buildings on
# the blocks. On the map layer, seen only from the top view, the street names and the route. Flat-colour meshes,
# no textures; drawing only: the simulation's ground stays a plane at y = 0 and judges the network, not this.
class_name StreetsView
extends Node3D

## The render layer of what only the map (the top view) shows.
const MAP_LAYER := 3
const ASPHALT := Color("#646a71")
const PAVEMENT := Color("#b7b1a6")
const KERB := Color("#5c6066")
const LINE := Color("#ffffff")
const GRASS := Color("#9cb683")
const WALLS: Array[Color] = [Color("#dccfbf"), Color("#c9b9a7"), Color("#e4ddd0"), Color("#bcab9b"),
		Color("#d3c4b1")]
const ROOF := Color("#7f776e")
const ROUTE := Color(0.12, 0.38, 0.86, 0.6)
const PAVEMENT_HEIGHT := 0.12
const LINE_WIDTH := 0.12
const DASH := 3.0
const GAP := 3.0
const RED := Color("#d62b1f")
const AMBER := Color("#f2a51a")
const GREEN := Color("#1fae4b")
const SIGN_BLUE := Color("#1f5fbf")
const SIGN_YELLOW := Color("#f5c518")

## The area the streets cover, on the ground (x, z).
var bounds := Rect2()
## Per signal head: its group and the materials of its red, amber and green lamps.
var _heads: Array[Dictionary] = []


## Builds everything from the network the bridge `sim` holds.
func build(sim: Node) -> void:
	var asphalt: Array[PackedVector2Array] = []
	var lanes: Array[PackedVector2Array] = []
	var paint: Array[PackedVector2Array] = []
	## Where the carriageway meets something else: [from, to, the way out of the carriageway].
	var edges: Array[Array] = []
	var started := false
	for lane in sim.lane_count():
		var centre: PackedVector2Array = sim.lane_centre(lane)
		var half: float = sim.lane_width(lane) / 2.0
		for i in centre.size() - 1:
			var a := centre[i]
			var b := centre[i + 1]
			var left := _left(b - a)
			var quad := PackedVector2Array([a + left * half, b + left * half, b - left * half, a - left * half])
			asphalt.append(quad)
			lanes.append(quad)
			for side: String in ["left", "right"]:
				if sim.lane_beyond(lane, side) == "kerb":
					var out := left if side == "left" else -left
					edges.append([a + out * half, b + out * half, out])
			if not started:
				bounds = Rect2(a, Vector2.ZERO)
				started = true
			bounds = bounds.expand(a).expand(b)
		# The lines on either side. Toward a median, this lane's own. Toward another lane: where both lanes have the
		# same line there, it is drawn once, from the lower-numbered lane, so that the dashes of a broken one stay
		# dashes (review of slice 3, round 1, F9); where they differ (a line that may be crossed from one side only),
		# each lane's own is drawn just inside it, side by side, whatever the lanes' numbers (round 2, F7).
		for side: String in ["left", "right"]:
			var line: String = sim.lane_line(lane, side)
			var beyond: String = sim.lane_beyond(lane, side)
			var toward := half if side == "left" else -half
			if beyond == "kerb" or line == "none" and beyond == "median":
				continue
			if beyond == "median":
				_line_along(paint, centre, toward, line == "broken")
				continue
			var other: int = sim.lane_neighbour(lane, side)
			# The side of the other lane that faces this one: its other side going the same way, the same side
			# going the opposite way.
			var facing := side if beyond == "opposite" else ("right" if side == "left" else "left")
			var theirs: String = sim.lane_line(other, facing) if other >= 0 else line
			if line == theirs:
				if line != "none" and lane < other:
					_line_along(paint, centre, toward, line == "broken")
			elif line != "none":
				_line_along(paint, centre, toward - signf(toward) * 0.1, line == "broken")
	var junctions: Array[PackedVector2Array] = []
	for area: PackedVector2Array in sim.polygons("junction"):
		asphalt.append(area)
		junctions.append(area)
	for area: PackedVector2Array in sim.polygons("median"):
		asphalt.append(area)
	var bays: Array[PackedVector2Array] = []
	for bay: PackedVector2Array in sim.polygons("bay"):
		asphalt.append(bay)
		bays.append(bay)
		_outline(paint, bay)
	for polygon: PackedVector2Array in bays + junctions:
		var middle := Vector2.ZERO
		for p in polygon:
			middle += p / polygon.size()
		for i in polygon.size():
			var a := polygon[i]
			var b := polygon[(i + 1) % polygon.size()]
			var out := _left(b - a)
			if out.dot((a + b) / 2.0 - middle) < 0.0:
				out = -out
			edges.append([a, b, out])
	_add_polygons("Carriageway", asphalt, 0.008, ASPHALT)
	for i in sim.stop_line_count():
		_stop_line(paint, sim.stop_line_ends(i), sim.stop_line_kind(i))
	for crossing: PackedVector2Array in sim.polygons("crossing"):
		_zebra(paint, crossing)
	_add_polygons("Lines", paint, 0.02, LINE)
	# Kerb stones along the edges, except where the ground beyond is carriageway too: a bay beside a lane, the lane
	# beside a bay, a bay beside a bay, a lane leaving a junction (review of slice 3, round 1, F10).
	var kerbs: Array[PackedVector2Array] = []
	var near := Near.new(asphalt)
	for edge in edges:
		_kerb_edge(kerbs, edge[0], edge[1], edge[2], near)
	_add_prisms("Kerbs", kerbs, PAVEMENT_HEIGHT + 0.01, KERB)
	_add_prisms("Pavements", sim.polygons("pavement"), PAVEMENT_HEIGHT, PAVEMENT)
	var blocks: Array = sim.polygons("block")
	_add_prisms("Blocks", blocks, PAVEMENT_HEIGHT, GRASS)
	for i in blocks.size():
		_buildings(i, blocks[i])
	for i in sim.head_count():
		_signal_head(sim.head_position(i), sim.head_facing(i), sim.head_group(i))
	for i in sim.sign_count():
		_sign(sim.sign_kind(i), sim.sign_limit(i), sim.sign_position(i), sim.sign_facing(i))
	_map_layer(sim)
	update_lights(sim)


## Lights each signal head's lamps as its group shows in the state on screen.
func update_lights(sim: Node) -> void:
	for head in _heads:
		var light: String = sim.light(head.group)
		_lamp(head.red, light == "red" or light == "red_amber", RED)
		_lamp(head.amber, light == "amber" or light == "red_amber", AMBER)
		_lamp(head.green, light == "green", GREEN)


## The street names and the route, flat on the ground, on the map layer.
func _map_layer(sim: Node) -> void:
	for i in sim.street_count():
		var at: Vector4 = sim.street_label(i)
		if at == Vector4.ZERO:
			continue
		var direction := Vector2(at.z, at.w)
		# Never upside down on the map (north up).
		if direction.x < -0.01 or (absf(direction.x) <= 0.01 and direction.y > 0.0):
			direction = -direction
		var label := Label3D.new()
		label.text = sim.street_name(i)
		label.font_size = 48
		label.pixel_size = 0.08
		label.modulate = Color("#20252b")
		label.outline_size = 12
		label.outline_modulate = Color("#ffffffd0")
		label.layers = 1 << (MAP_LAYER - 1)
		label.basis = Basis(Vector3.UP, atan2(-direction.y, direction.x)) * Basis(Vector3.RIGHT, -PI / 2.0)
		label.position = Vector3(at.x, 0.3, at.y)
		add_child(label)
	var route: PackedVector2Array = sim.route_points()
	var ribbon: Array[PackedVector2Array] = []
	for i in route.size() - 1:
		var a := route[i]
		var b := route[i + 1]
		if a.distance_to(b) < 0.01:
			continue
		var left := _left(b - a) * 0.9
		ribbon.append(PackedVector2Array([a + left, b + left, b - left, a - left]))
	var mesh := _add_polygons("Route", ribbon, 0.25, ROUTE)
	if mesh != null:
		mesh.layers = 1 << (MAP_LAYER - 1)


## A painted line along a lane's side `offset` metres to its left (negative: right), solid or in dashes.
func _line_along(rects: Array[PackedVector2Array], centre: PackedVector2Array, offset: float, broken: bool) -> void:
	# The dashes keep their rhythm along the whole line, from one point of the centre line to the next, however
	# finely it is given (review of slice 3, round 4, F6).
	var walked := 0.0
	for i in centre.size() - 1:
		var a := centre[i]
		var b := centre[i + 1]
		var along := (b - a).normalized()
		var left := _left(b - a)
		var length := a.distance_to(b)
		var w := left * (LINE_WIDTH / 2.0)
		var from := 0.0
		while from < length:
			var to := length
			if broken:
				var phase := fmod(walked + from, DASH + GAP)
				if phase >= DASH:
					# In a gap: on to the next dash.
					from += DASH + GAP - phase
					continue
				to = minf(length, from + DASH - phase)
			var p := a + along * from + left * offset
			var q := a + along * to + left * offset
			rects.append(PackedVector2Array([p + w, q + w, q - w, p - w]))
			from = to
		walked += length


## Kerb stones along the carriageway's edge from `a` to `b`, the ground beyond it lying toward `out`, in pieces of
## half a metre, leaving out each piece where the ground just beyond is carriageway (in `near`); the pieces kept in a
## row make one strip.
func _kerb_edge(strips: Array[PackedVector2Array], a: Vector2, b: Vector2, out: Vector2, near: Near) -> void:
	var length := a.distance_to(b)
	if length < 0.01:
		return
	var pieces := maxi(1, ceili(length / 0.5))
	var run := -1
	for k in pieces + 1:
		var open := true
		if k < pieces:
			# Two probes, so that one landing on the edge between two bays cannot leave a piece standing there.
			open = near.holds(a.lerp(b, (k + 0.3) / pieces) + out * 0.3) or near.holds(
					a.lerp(b, (k + 0.7) / pieces) + out * 0.3)
		if not open and run < 0:
			run = k
		elif open and run >= 0:
			var p := a.lerp(b, float(run) / pieces)
			var q := a.lerp(b, float(k) / pieces)
			strips.append(PackedVector2Array([p, q, q + out * 0.18, p + out * 0.18]))
			run = -1


## The carriageway's polygons, found by their bounding boxes first, for the kerb's many questions.
class Near:
	var _polygons: Array[PackedVector2Array] = []
	var _boxes: Array[Rect2] = []

	func _init(polygons: Array[PackedVector2Array]) -> void:
		for polygon in polygons:
			var box := Rect2(polygon[0], Vector2.ZERO)
			for p in polygon:
				box = box.expand(p)
			_polygons.append(polygon)
			_boxes.append(box.grow(0.01))

	## Whether `p` lies inside one of the polygons.
	func holds(p: Vector2) -> bool:
		for i in _polygons.size():
			if _boxes[i].has_point(p) and Geometry2D.is_point_in_polygon(p, _polygons[i]):
				return true
		return false


## A painted outline round a polygon.
func _outline(rects: Array[PackedVector2Array], polygon: PackedVector2Array) -> void:
	for i in polygon.size():
		var a := polygon[i]
		var b := polygon[(i + 1) % polygon.size()]
		var w := _left(b - a) * (LINE_WIDTH / 2.0)
		rects.append(PackedVector2Array([a + w, b + w, b - w, a - w]))


## A stop line (a solid bar) or a give-way line (a dashed one) between its ends.
func _stop_line(rects: Array[PackedVector2Array], ends: PackedVector2Array, kind: String) -> void:
	if ends.size() < 2:
		return
	var a := ends[0]
	var b := ends[1]
	var along := (b - a).normalized()
	var length := a.distance_to(b)
	var thick := _left(b - a) * (0.15 if kind != "give_way" else 0.1)
	var dash := length if kind != "give_way" else 0.5
	var gap := 0.0 if kind != "give_way" else 0.3
	var from := 0.0
	while from < length:
		var to := minf(length, from + dash)
		var p := a + along * from
		var q := a + along * to
		rects.append(PackedVector2Array([p + thick, q + thick, q - thick, p - thick]))
		from = to + gap


## The network checks that edge 0–1 goes across traffic and 0–3 along it, even on a square crossing.
func _zebra(rects: Array[PackedVector2Array], area: PackedVector2Array) -> void:
	if area.size() < 4:
		return
	var origin := area[0]
	var across := area[1] - area[0]
	var along := area[3] - area[0]
	var width := across.length()
	var unit := across.normalized()
	var at := 0.25
	while at + 0.5 <= width:
		var p := origin + unit * at
		var q := origin + unit * (at + 0.5)
		rects.append(PackedVector2Array([p, q, q + along, p + along]))
		at += 1.0


## Box buildings on a block: along its longer side, lots of about 16 m, each a box set back from the pavement,
## its height and colour fixed by its place in the list (drawing only).
func _buildings(index: int, block: PackedVector2Array) -> void:
	if block.size() != 4:
		return
	var area := Rect2(block[0], Vector2.ZERO)
	for p in block:
		area = area.expand(p)
	area = area.grow(-3.0)
	if area.size.x < 6.0 or area.size.y < 6.0:
		return
	var long_x := area.size.x >= area.size.y
	var length := area.size.x if long_x else area.size.y
	var depth := minf(14.0, (area.size.y if long_x else area.size.x) / 2.0 - 1.0)
	var lots := maxi(1, int(length / 16.0))
	var lot := length / lots
	var walls: Array[Array] = []
	walls.resize(WALLS.size())
	for w in walls.size():
		walls[w] = []
	for side in 2:
		for k in lots:
			var pick := index * 31 + k * 7 + side * 3
			var height := 6.0 + float(pick % 5) * 3.0
			var start := k * lot + 1.0
			var footprint: Rect2
			if long_x:
				var z := area.position.y if side == 0 else area.end.y - depth
				footprint = Rect2(area.position.x + start, z, lot - 2.0, depth)
			else:
				var x := area.position.x if side == 0 else area.end.x - depth
				footprint = Rect2(x, area.position.y + start, depth, lot - 2.0)
			var corners := PackedVector2Array([footprint.position, Vector2(footprint.end.x, footprint.position.y),
					footprint.end, Vector2(footprint.position.x, footprint.end.y)])
			walls[pick % WALLS.size()].append([corners, height])
	for w in walls.size():
		if walls[w].is_empty():
			continue
		var st := SurfaceTool.new()
		st.begin(Mesh.PRIMITIVE_TRIANGLES)
		for house: Array in walls[w]:
			_prism(st, house[0], PAVEMENT_HEIGHT, house[1])
		_add_mesh("Buildings %d" % w, st, WALLS[w])
	# Roofs: a darker cap just above each box.
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for w in walls.size():
		for house: Array in walls[w]:
			_flat(st, house[0], house[1] + 0.02)
	_add_mesh("Roofs", st, ROOF)


## A signal head on its pole: a housing facing `facing`, its three lamps red, amber and green from the top.
func _signal_head(at: Vector2, facing: Vector2, group: int) -> void:
	var head := Node3D.new()
	head.position = Vector3(at.x, 0.0, at.y)
	head.rotation.y = atan2(facing.x, facing.y)
	add_child(head)
	_part(head, _cylinder(0.07, 3.3), Vector3(0, 1.65, 0), Color("#4b5056"))
	_part(head, _box(Vector3(0.36, 1.0, 0.24)), Vector3(0, 3.0, 0), Color("#24282d"))
	var lamps := {"group": group}
	for k in 3:
		var colour: String = ["red", "amber", "green"][k]
		var lamp := MeshInstance3D.new()
		var disc := CylinderMesh.new()
		disc.top_radius = 0.11
		disc.bottom_radius = 0.11
		disc.height = 0.04
		lamp.mesh = disc
		lamp.rotation.x = PI / 2.0
		lamp.position = Vector3(0, 3.3 - k * 0.3, 0.13)
		var material := StandardMaterial3D.new()
		lamp.material_override = material
		head.add_child(lamp)
		lamps[colour] = material
	_heads.append(lamps)


## A lamp lit (bright and glowing) or dark.
func _lamp(material: StandardMaterial3D, lit: bool, color: Color) -> void:
	material.albedo_color = color if lit else color.darkened(0.8)
	material.emission_enabled = lit
	material.emission = color
	material.emission_energy_multiplier = 2.0


## A sign on its post: the panel faces `facing`, its pictogram drawn from simple shapes and words.
func _sign(kind: String, limit: int, at: Vector2, facing: Vector2) -> void:
	var post := Node3D.new()
	post.position = Vector3(at.x, 0.0, at.y)
	post.rotation.y = atan2(facing.x, facing.y)
	add_child(post)
	_part(post, _cylinder(0.035, 2.4), Vector3(0, 1.2, 0), Color("#8a8f95"))
	var panel := Node3D.new()
	panel.position = Vector3(0, 2.2, 0.05)
	post.add_child(panel)
	# The panel's outer shape, which its grey back repeats.
	var outer: PackedVector2Array
	match kind:
		"stop":
			outer = _ring(8, 0.42, PI / 8.0)
			_shape(panel, outer, Color.WHITE, 0.0)
			_shape(panel, _ring(8, 0.38, PI / 8.0), RED, 0.005)
			_words(panel, "STOP", 30, Color.WHITE)
		"give_way":
			outer = _ring(3, 0.46, -PI / 2.0)
			_shape(panel, outer, RED, 0.0)
			_shape(panel, _ring(3, 0.3, -PI / 2.0), Color.WHITE, 0.005)
		"priority_road":
			outer = _ring(4, 0.42, 0.0)
			_shape(panel, outer, Color.WHITE, 0.0)
			_shape(panel, _ring(4, 0.3, 0.0), SIGN_YELLOW, 0.005)
		"speed_limit":
			outer = _ring(32, 0.4, 0.0)
			_shape(panel, outer, RED, 0.0)
			_shape(panel, _ring(32, 0.32, 0.0), Color.WHITE, 0.005)
			_words(panel, str(limit), 40, Color("#111111"))
		"no_entry":
			outer = _ring(32, 0.4, 0.0)
			_shape(panel, outer, RED, 0.0)
			_shape(panel, _rect(0.52, 0.12), Color.WHITE, 0.005)
		"one_way":
			outer = _rect(0.5, 0.7)
			_shape(panel, outer, SIGN_BLUE, 0.0)
			_shape(panel, _rect(0.1, 0.36, Vector2(0, -0.08)), Color.WHITE, 0.005)
			_shape(panel, _ring(3, 0.17, PI / 2.0, Vector2(0, 0.15)), Color.WHITE, 0.005)
		"pedestrian_crossing":
			outer = _rect(0.6, 0.6)
			_shape(panel, outer, SIGN_BLUE, 0.0)
			_shape(panel, _ring(3, 0.26, PI / 2.0, Vector2(0, -0.02)), Color.WHITE, 0.005)
			for k in 3:
				_shape(panel, _rect(0.06, 0.12, Vector2(-0.1 + k * 0.1, -0.1)), Color("#111111"), 0.01)
		_:
			outer = _rect(0.5, 0.5)
			_shape(panel, outer, Color.WHITE, 0.0)
	# The back of the panel, grey, the same shape just behind it (mirrored, as seen from behind).
	var back := Node3D.new()
	back.position = Vector3(0, 2.2, 0.04)
	back.rotation.y = PI
	post.add_child(back)
	var mirrored := PackedVector2Array()
	for p in outer:
		mirrored.append(Vector2(-p.x, p.y))
	_shape(back, mirrored, Color("#9aa0a6"), 0.0)


## A regular polygon of `sides` corners at `radius` from `centre`, the first at angle `turn` (0 is to the right,
## counter-clockwise, y up).
func _ring(sides: int, radius: float, turn: float, centre := Vector2.ZERO) -> PackedVector2Array:
	var points := PackedVector2Array()
	for k in sides:
		var angle := turn + TAU * k / sides
		points.append(centre + Vector2(cos(angle), sin(angle)) * radius)
	return points


func _rect(width: float, height: float, centre := Vector2.ZERO) -> PackedVector2Array:
	var w := width / 2.0
	var h := height / 2.0
	return PackedVector2Array([centre + Vector2(-w, -h), centre + Vector2(w, -h), centre + Vector2(w, h),
			centre + Vector2(-w, h)])


## A flat shape in the panel's plane (x right, y up), `lift` metres in front of it.
func _shape(panel: Node3D, outline: PackedVector2Array, color: Color, lift: float) -> void:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	st.set_normal(Vector3.BACK)
	for k in range(1, outline.size() - 1):
		for p: Vector2 in [outline[0], outline[k], outline[k + 1]]:
			st.add_vertex(Vector3(p.x, p.y, lift))
	var instance := MeshInstance3D.new()
	instance.mesh = st.commit()
	instance.material_override = TrainingGround.flat_material(color)
	panel.add_child(instance)


func _words(panel: Node3D, text: String, size: int, color: Color) -> void:
	var label := Label3D.new()
	label.text = text
	label.font_size = size
	label.pixel_size = 0.006
	label.modulate = color
	label.outline_size = 0
	# Seen from behind, the grey back hides it.
	label.double_sided = true
	label.position = Vector3(0, 0, 0.02)
	panel.add_child(label)


func _part(parent: Node3D, mesh: Mesh, at: Vector3, color: Color) -> void:
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	instance.position = at
	instance.material_override = TrainingGround.flat_material(color)
	parent.add_child(instance)


func _cylinder(radius: float, height: float) -> CylinderMesh:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = height
	return mesh


func _box(size: Vector3) -> BoxMesh:
	var mesh := BoxMesh.new()
	mesh.size = size
	return mesh


## One mesh of flat polygons (x, z on the ground) at height `y`, in one colour; returns it, or null if empty.
func _add_polygons(node_name: String, polygons: Array, y: float, color: Color) -> MeshInstance3D:
	if polygons.is_empty():
		return null
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for polygon: PackedVector2Array in polygons:
		_flat(st, polygon, y)
	return _add_mesh(node_name, st, color)


## Polygons raised to `height`: their tops and their sides.
func _add_prisms(node_name: String, polygons: Array, height: float, color: Color) -> void:
	if polygons.is_empty():
		return
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for polygon: PackedVector2Array in polygons:
		_prism(st, polygon, 0.0, height)
	_add_mesh(node_name, st, color)


func _prism(st: SurfaceTool, polygon: PackedVector2Array, bottom: float, top: float) -> void:
	_flat(st, polygon, top)
	for i in polygon.size():
		var a := polygon[i]
		var b := polygon[(i + 1) % polygon.size()]
		var out := -_left(b - a)
		st.set_normal(Vector3(out.x, 0.0, out.y))
		for v: Vector3 in [Vector3(a.x, bottom, a.y), Vector3(b.x, bottom, b.y), Vector3(b.x, top, b.y),
				Vector3(a.x, bottom, a.y), Vector3(b.x, top, b.y), Vector3(a.x, top, a.y)]:
			st.add_vertex(v)


## A flat polygon at height `y`, facing up.
func _flat(st: SurfaceTool, polygon: PackedVector2Array, y: float) -> void:
	var triangles := Geometry2D.triangulate_polygon(polygon)
	st.set_normal(Vector3.UP)
	for index in triangles:
		var p := polygon[index]
		st.add_vertex(Vector3(p.x, y, p.y))


func _add_mesh(node_name: String, st: SurfaceTool, color: Color) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.name = node_name
	instance.mesh = st.commit()
	var material := TrainingGround.flat_material(color)
	if color.a < 1.0:
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	instance.material_override = material
	add_child(instance)
	return instance


## The left of travel along `direction` (x east, z south on the ground), a unit vector.
static func _left(direction: Vector2) -> Vector2:
	var d := direction.normalized()
	return Vector2(d.y, -d.x)
