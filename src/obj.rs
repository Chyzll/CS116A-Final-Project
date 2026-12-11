use crate::{
    polymesh::{PolyMesh, Triangle},
    shape::ShapeData,
};
use glam::Vec3;
use std::{fs, path::Path};

fn index(text: &str, count: usize) -> Result<usize, String> {
    let n: isize = text.parse().map_err(|_| format!("invalid index {text}"))?;
    let i = if n < 0 { count as isize + n } else { n - 1 };
    if i < 0 || i as usize >= count {
        return Err(format!("index {text} out of range"));
    }
    Ok(i as usize)
}

fn vector(mut words: std::str::SplitWhitespace<'_>) -> Result<Vec3, String> {
    let mut xyz = [0.0f32; 3];
    for value in &mut xyz {
        *value = words
            .next()
            .and_then(|s| s.parse().ok())
            .filter(|v: &f32| v.is_finite())
            .ok_or("expected three finite coordinates")?;
    }
    Ok(Vec3::from_array(xyz))
}

pub fn load(path: &Path, data: ShapeData) -> Result<PolyMesh, String> {
    let source = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&source, data).map_err(|e| format!("{}: {e}", path.display()))
}

fn parse(source: &str, data: ShapeData) -> Result<PolyMesh, String> {
    let mut mesh = PolyMesh {
        data,
        vertices: vec![],
        normals: vec![],
        triangles: vec![],
    };
    for (line_no, line) in source.lines().enumerate() {
        let mut words = line.split('#').next().unwrap().split_whitespace();
        let result = (|| -> Result<(), String> {
            match words.next() {
                Some("v") => mesh.vertices.push(vector(words)?),
                Some("vn") => mesh.normals.push(
                    vector(words)?
                        .try_normalize()
                        .ok_or("normal must be nonzero")?,
                ),
                Some("f") => {
                    let mut triangle = Triangle {
                        vertex: [0; 3],
                        normal: [None; 3],
                    };
                    for corner in 0..3 {
                        let mut fields = words.next().ok_or("face needs three corners")?.split('/');
                        triangle.vertex[corner] =
                            index(fields.next().unwrap(), mesh.vertices.len())?;
                        fields.next(); // UVs are ignored.
                        if let Some(n) = fields.next() {
                            triangle.normal[corner] = Some(index(n, mesh.normals.len())?);
                        }
                        if fields.next().is_some() {
                            return Err("invalid face corner".into());
                        }
                    }
                    if words.next().is_some() {
                        return Err("triangulate faces before export".into());
                    }
                    mesh.triangles.push(triangle);
                }
                _ => {}
            }
            Ok(())
        })();
        result.map_err(|e| format!("line {}: {e}", line_no + 1))?;
    }
    if mesh.triangles.is_empty() {
        return Err("no triangles in OBJ".into());
    }
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        material::Material,
        ray::Ray,
        shape::{Shape, Transform},
    };
    use glam::Quat;

    fn data() -> ShapeData {
        ShapeData {
            material: Material::lambert(Vec3::ONE),
            transform: Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE),
        }
    }

    #[test]
    fn nearest_hit_interpolates_independently_indexed_normals() {
        let source = "v 0 0 1\nv 1 0 1\nv 0 1 1\nv 0 0 0\nv 1 0 0\nv 0 1 0\n\
                      vn 0 0 1\nvn 0 1 0\nvn 1 0 0\nf 1//3 2//2 3//1\nf -3 -2 -1";
        let mesh = parse(source, data()).unwrap();
        let ray = Ray::new(Vec3::new(0.25, 0.25, 2.0), -Vec3::Z);
        let (t, normal) = mesh.local_hit(&ray, 0.0, 4.0).unwrap();
        assert_eq!(t, 1.0);
        assert!(normal.abs_diff_eq(Vec3::new(0.5, 0.25, 0.25).normalize(), 1e-5));
        assert_eq!(mesh.local_hit(&ray, 1.5, 3.0), Some((2.0, Vec3::Z)));
        assert!(mesh.local_hit(&ray, 0.0, 0.9).is_none());
    }

    #[test]
    fn invalid_faces_report_the_line() {
        for face in ["f 1 2 3 1", "f 0 2 3", "f 1//1 2 3"] {
            let input = format!("v 0 0 0\nv 1 0 0\nv 0 1 0\n{face}");
            assert!(parse(&input, data()).err().unwrap().starts_with("line 4:"));
        }
    }
}
