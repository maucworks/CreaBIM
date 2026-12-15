//! Boolean operations on closed polygon meshes (union, difference,
//! intersection) with BSP trees, after Evan Wallace's csg.js. Architectural
//! solids have few faces, so the simple, robust BSP approach is fast enough
//! and needs no exact arithmetic.

use glam::DVec3;

const EPS: f64 = 1e-7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BoolOp {
    Union,
    Difference,
    Intersection,
}

impl BoolOp {
    pub const ALL: [BoolOp; 3] = [BoolOp::Difference, BoolOp::Union, BoolOp::Intersection];

    pub fn label(self) -> &'static str {
        match self {
            BoolOp::Union => "Union",
            BoolOp::Difference => "Subtract",
            BoolOp::Intersection => "Intersect",
        }
    }
}

/// A convex or concave planar polygon, its corners counter-clockwise seen
/// from outside.
#[derive(Clone, Debug)]
pub struct Polygon {
    pub points: Vec<DVec3>,
    plane: Plane,
}

#[derive(Clone, Copy, Debug)]
struct Plane {
    n: DVec3,
    w: f64,
}

impl Plane {
    fn from_points(p: &[DVec3]) -> Option<Plane> {
        // Newell's method copes with slightly non-planar and concave faces
        let mut n = DVec3::ZERO;
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            n += DVec3::new(
                (a.y - b.y) * (a.z + b.z),
                (a.z - b.z) * (a.x + b.x),
                (a.x - b.x) * (a.y + b.y),
            );
        }
        let n = n.try_normalize()?;
        let c = p.iter().copied().sum::<DVec3>() / p.len() as f64;
        Some(Plane { n, w: n.dot(c) })
    }

    fn flip(&mut self) {
        self.n = -self.n;
        self.w = -self.w;
    }

    /// Put `poly` (or its pieces) into the right lists.
    fn split(
        &self,
        poly: &Polygon,
        coplanar_front: &mut Vec<Polygon>,
        coplanar_back: &mut Vec<Polygon>,
        front: &mut Vec<Polygon>,
        back: &mut Vec<Polygon>,
    ) {
        const COPLANAR: u8 = 0;
        const FRONT: u8 = 1;
        const BACK: u8 = 2;
        let mut kind = 0u8;
        let types: Vec<u8> = poly
            .points
            .iter()
            .map(|p| {
                let t = self.n.dot(*p) - self.w;
                let k = if t < -EPS {
                    BACK
                } else if t > EPS {
                    FRONT
                } else {
                    COPLANAR
                };
                kind |= k;
                k
            })
            .collect();
        match kind {
            COPLANAR => {
                if self.n.dot(poly.plane.n) > 0.0 {
                    coplanar_front.push(poly.clone());
                } else {
                    coplanar_back.push(poly.clone());
                }
            }
            FRONT => front.push(poly.clone()),
            BACK => back.push(poly.clone()),
            _ => {
                let (mut f, mut b) = (Vec::new(), Vec::new());
                let n = poly.points.len();
                for i in 0..n {
                    let j = (i + 1) % n;
                    let (ti, tj) = (types[i], types[j]);
                    let (vi, vj) = (poly.points[i], poly.points[j]);
                    if ti != BACK {
                        f.push(vi);
                    }
                    if ti != FRONT {
                        b.push(vi);
                    }
                    if (ti | tj) == (FRONT | BACK) {
                        let t = (self.w - self.n.dot(vi)) / self.n.dot(vj - vi);
                        let v = vi + (vj - vi) * t;
                        f.push(v);
                        b.push(v);
                    }
                }
                if f.len() >= 3 {
                    front.push(Polygon {
                        points: f,
                        plane: poly.plane,
                    });
                }
                if b.len() >= 3 {
                    back.push(Polygon {
                        points: b,
                        plane: poly.plane,
                    });
                }
            }
        }
    }
}

impl Polygon {
    pub fn new(points: Vec<DVec3>) -> Option<Polygon> {
        if points.len() < 3 {
            return None;
        }
        let plane = Plane::from_points(&points)?;
        Some(Polygon { points, plane })
    }

    fn flip(&mut self) {
        self.points.reverse();
        self.plane.flip();
    }
}

#[derive(Default)]
struct Node {
    plane: Option<Plane>,
    front: Option<Box<Node>>,
    back: Option<Box<Node>>,
    polygons: Vec<Polygon>,
}

impl Node {
    fn new(polys: Vec<Polygon>) -> Node {
        let mut n = Node::default();
        n.build(polys);
        n
    }

    fn invert(&mut self) {
        for p in &mut self.polygons {
            p.flip();
        }
        if let Some(pl) = &mut self.plane {
            pl.flip();
        }
        if let Some(f) = &mut self.front {
            f.invert();
        }
        if let Some(b) = &mut self.back {
            b.invert();
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }

    /// The parts of `polys` outside this solid.
    fn clip_polygons(&self, polys: Vec<Polygon>) -> Vec<Polygon> {
        let Some(plane) = self.plane else {
            return polys;
        };
        let (mut front, mut back) = (Vec::new(), Vec::new());
        for p in &polys {
            let (mut cf, mut cb) = (Vec::new(), Vec::new());
            plane.split(p, &mut cf, &mut cb, &mut front, &mut back);
            front.extend(cf);
            back.extend(cb);
        }
        let mut front = match &self.front {
            Some(f) => f.clip_polygons(front),
            None => front,
        };
        let back = match &self.back {
            Some(b) => b.clip_polygons(back),
            None => vec![],
        };
        front.extend(back);
        front
    }

    fn clip_to(&mut self, other: &Node) {
        self.polygons = other.clip_polygons(std::mem::take(&mut self.polygons));
        if let Some(f) = &mut self.front {
            f.clip_to(other);
        }
        if let Some(b) = &mut self.back {
            b.clip_to(other);
        }
    }

    fn all_polygons(&self) -> Vec<Polygon> {
        let mut out = self.polygons.clone();
        if let Some(f) = &self.front {
            out.extend(f.all_polygons());
        }
        if let Some(b) = &self.back {
            out.extend(b.all_polygons());
        }
        out
    }

    fn build(&mut self, polys: Vec<Polygon>) {
        self.build_at(polys, 0);
    }

    /// As [`Node::build`], `depth` deep: past a depth no sound solid
    /// needs, what is left stays in this node rather than recursing on
    /// until the stack runs out.
    fn build_at(&mut self, polys: Vec<Polygon>, depth: usize) {
        if polys.is_empty() {
            return;
        }
        if depth > 600 {
            self.polygons.extend(polys);
            return;
        }
        let plane = *self.plane.get_or_insert(polys[0].plane);
        let (mut front, mut back) = (Vec::new(), Vec::new());
        let (mut cf, mut cb) = (Vec::new(), Vec::new());
        for p in &polys {
            plane.split(p, &mut cf, &mut cb, &mut front, &mut back);
        }
        self.polygons.extend(cf);
        self.polygons.extend(cb);
        if !front.is_empty() {
            self.front
                .get_or_insert_with(Default::default)
                .build_at(front, depth + 1);
        }
        if !back.is_empty() {
            self.back
                .get_or_insert_with(Default::default)
                .build_at(back, depth + 1);
        }
    }
}

/// `a op b`, both closed and outward-facing.
pub fn boolean(a: Vec<Polygon>, b: Vec<Polygon>, op: BoolOp) -> Vec<Polygon> {
    let mut a = Node::new(a);
    let mut b = Node::new(b);
    match op {
        BoolOp::Union => {
            a.clip_to(&b);
            b.clip_to(&a);
            b.invert();
            b.clip_to(&a);
            b.invert();
            a.build(b.all_polygons());
            a.all_polygons()
        }
        BoolOp::Difference => {
            a.invert();
            a.clip_to(&b);
            b.clip_to(&a);
            b.invert();
            b.clip_to(&a);
            b.invert();
            a.build(b.all_polygons());
            a.invert();
            a.all_polygons()
        }
        BoolOp::Intersection => {
            a.invert();
            b.clip_to(&a);
            b.invert();
            a.clip_to(&b);
            b.clip_to(&a);
            a.build(b.all_polygons());
            a.invert();
            a.all_polygons()
        }
    }
}

/// Polygons of an edit mesh, moved by `offset`.
pub fn from_mesh(m: &crate::EditMesh, offset: DVec3) -> Vec<Polygon> {
    let mut out = vec![];
    for f in &m.faces {
        let pts: Vec<DVec3> = f.iter().map(|&v| m.vertices[v as usize] + offset).collect();
        let Some(p) = Polygon::new(pts.clone()) else {
            continue;
        };
        if pts.len() == 3 {
            out.push(p);
            continue;
        }
        // a face no longer flat (a corner dragged off its plane) goes in as
        // triangles, which always are: cut as one, it split without end
        // and the stack ran out (MU39 crash)
        let bent = pts
            .iter()
            .any(|q| (p.plane.n.dot(*q) - p.plane.w).abs() > 1e-7);
        // a cut splits a face as if it were convex: a concave one (an L, a
        // U) crossed more than twice came out as one piece joining parts
        // that are apart, so it goes in as convex pieces
        if !bent && is_convex(&pts, p.plane.n) {
            out.push(p);
            continue;
        }
        let pieces = convex_pieces(&pts, p.plane.n, !bent);
        if pieces.is_empty() {
            // an outline the triangulation can't take (it crosses itself):
            // as before, a fan when bent, else whole
            if bent {
                for i in 1..pts.len() - 1 {
                    out.extend(Polygon::new(vec![pts[0], pts[i], pts[i + 1]]));
                }
            } else {
                out.push(p);
            }
            continue;
        }
        for piece in pieces {
            let points = piece.iter().map(|&i| pts[i]).collect();
            if bent {
                out.extend(Polygon::new(points));
            } else {
                out.push(Polygon {
                    points,
                    plane: p.plane,
                });
            }
        }
    }
    out
}

/// Whether the polygon turns the same way at every corner, seen along `n`.
fn is_convex(pts: &[DVec3], n: DVec3) -> bool {
    let m = pts.len();
    (0..m).all(|i| {
        let (a, b, c) = (pts[i], pts[(i + 1) % m], pts[(i + 2) % m]);
        (b - a).cross(c - b).dot(n) >= -1e-9
    })
}

/// A face as convex pieces, as corner indices counter-clockwise about `n`
/// (none when the outline can't be triangulated whole):
/// ear-clipped into triangles, then (when `join`) joined again across each
/// inner edge where the two stay convex together (Hertel–Mehlhorn), so an
/// L or a U comes back as two or three faces, not a fan of triangles.
fn convex_pieces(pts: &[DVec3], n: DVec3, join: bool) -> Vec<Vec<usize>> {
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    let flat: Vec<glam::DVec2> = pts
        .iter()
        .map(|p| glam::DVec2::new(p.dot(u), p.dot(v)))
        .collect();
    let mut pieces: Vec<Vec<usize>> = crate::polygon::triangulate(&flat)
        .into_iter()
        .map(|t| t.to_vec())
        .collect();
    if pieces.len() != pts.len() - 2 {
        return vec![];
    }
    if !join {
        return pieces;
    }
    let convex = |r: &[usize]| {
        let m = r.len();
        (0..m).all(|i| {
            let (a, b, c) = (flat[r[i]], flat[r[(i + 1) % m]], flat[r[(i + 2) % m]]);
            (b - a).perp_dot(c - b) >= -1e-9
        })
    };
    'again: loop {
        for i in 0..pieces.len() {
            for j in i + 1..pieces.len() {
                if let Some(m) = joined(&pieces[i], &pieces[j]) {
                    if convex(&m) {
                        pieces[i] = m;
                        pieces.remove(j);
                        continue 'again;
                    }
                }
            }
        }
        return pieces;
    }
}

/// Two counter-clockwise pieces sharing an edge, as one.
fn joined(a: &[usize], b: &[usize]) -> Option<Vec<usize>> {
    let (na, nb) = (a.len(), b.len());
    for i in 0..na {
        let (x, y) = (a[i], a[(i + 1) % na]);
        if let Some(k) = (0..nb).find(|&k| b[k] == y && b[(k + 1) % nb] == x) {
            // round a from y back to x, then b on from x to just before y
            let mut out: Vec<usize> = (1..=na).map(|s| a[(i + s) % na]).collect();
            out.extend((2..nb).map(|s| b[(k + s) % nb]));
            return Some(out);
        }
    }
    None
}

/// An edit mesh from polygons, welding corners that coincide.
pub fn to_mesh(polys: &[Polygon], offset: DVec3) -> crate::EditMesh {
    use std::collections::HashMap;
    let mut m = crate::EditMesh::default();
    let mut ids: HashMap<(i64, i64, i64), u32> = HashMap::new();
    let key = |p: DVec3| {
        (
            (p.x * 1e6).round() as i64,
            (p.y * 1e6).round() as i64,
            (p.z * 1e6).round() as i64,
        )
    };
    for p in polys {
        let mut face: Vec<u32> = Vec::new();
        for &q in &p.points {
            let id = *ids.entry(key(q)).or_insert_with(|| {
                m.vertices.push(q - offset);
                m.vertices.len() as u32 - 1
            });
            if face.last() != Some(&id) && face.first() != Some(&id) || face.is_empty() {
                face.push(id);
            }
        }
        if face.len() >= 3 {
            m.faces.push(face);
        }
    }
    m
}

/// A U-shaped block `h` high, 3 × 3 m with a 1 × 2 m notch from the top
/// edge (7 m² in plan), its top and bottom one concave face each.
#[cfg(test)]
pub(crate) fn u_prism(h: f64) -> crate::EditMesh {
    let outline = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ];
    let n = outline.len() as u32;
    let mut m = crate::EditMesh::default();
    for z in [0.0, h] {
        m.vertices
            .extend(outline.iter().map(|&(x, y)| DVec3::new(x, y, z)));
    }
    m.faces.push((0..n).rev().collect());
    m.faces.push((n..2 * n).collect());
    for i in 0..n {
        let j = (i + 1) % n;
        m.faces.push(vec![i, j, n + j, n + i]);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EditMesh;

    fn cube(size: f64, at: DVec3) -> Vec<Polygon> {
        from_mesh(&EditMesh::cuboid(DVec3::splat(size)), at)
    }

    fn volume(p: &[Polygon]) -> f64 {
        to_mesh(p, DVec3::ZERO).volume()
    }

    #[test]
    fn cutting_a_cube_out_of_a_cube_removes_its_volume() {
        let a = cube(2.0, DVec3::ZERO);
        let b = cube(1.0, DVec3::new(1.0, 0.5, 0.5));
        // half of b is inside a
        let d = boolean(a.clone(), b.clone(), BoolOp::Difference);
        assert!((volume(&d) - (8.0 - 0.5)).abs() < 1e-6, "{}", volume(&d));
        let u = boolean(a.clone(), b.clone(), BoolOp::Union);
        assert!((volume(&u) - 8.5).abs() < 1e-6);
        let i = boolean(a, b, BoolOp::Intersection);
        assert!((volume(&i) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_concave_face_is_cut_where_the_plane_crosses_it_four_times() {
        // a U of 7 m² stood 1 m high: its top and bottom are one face each,
        // and the plane y = 2 crosses both arms of it
        let u = from_mesh(&u_prism(1.0), DVec3::ZERO);
        let above = from_mesh(
            &EditMesh::cuboid(DVec3::new(5.0, 2.0, 3.0)),
            // a cuboid stands on its own zero: this one runs z -1..2
            DVec3::new(1.5, 3.0, -1.0),
        );
        let d = boolean(u.clone(), above.clone(), BoolOp::Difference);
        assert!((volume(&d) - 5.0).abs() < 1e-6, "below: {}", volume(&d));
        let i = boolean(u, above, BoolOp::Intersection);
        assert!((volume(&i) - 2.0).abs() < 1e-6, "arms: {}", volume(&i));
        // the arm ends are two blocks: no face reaches across the notch
        for p in &i {
            assert!(
                p.points.iter().all(|q| q.x <= 1.0 + 1e-9)
                    || p.points.iter().all(|q| q.x >= 2.0 - 1e-9),
                "a face across the notch: {:?}",
                p.points
            );
        }
    }

    #[test]
    fn a_concave_face_goes_in_as_a_few_convex_pieces() {
        let p = from_mesh(&u_prism(1.0), DVec3::ZERO);
        // eight sides, and the top and bottom in at most three pieces each
        assert!(p.len() <= 8 + 3 + 3, "{} pieces", p.len());
        for q in &p {
            assert!(is_convex(&q.points, q.plane.n), "{:?}", q.points);
        }
        assert!((volume(&p) - 7.0).abs() < 1e-9);
    }

    #[test]
    fn a_hole_through_a_wall() {
        let wall = from_mesh(&EditMesh::cuboid(DVec3::new(4.0, 0.2, 3.0)), DVec3::ZERO);
        let hole = from_mesh(
            &EditMesh::cuboid(DVec3::new(1.0, 1.0, 1.0)),
            DVec3::new(1.5, -0.4, 1.0),
        );
        let d = boolean(wall, hole, BoolOp::Difference);
        assert!((volume(&d) - (4.0 * 0.2 * 3.0 - 0.2)).abs() < 1e-6);
    }
}
