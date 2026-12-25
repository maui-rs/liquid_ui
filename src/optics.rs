//! Signed-distance optics. All geometry is in logical pixels, including the
//! bevel. The shorter dimension limits the bevel of narrow controls.
fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
use crate::{Glass, GlassSettings, Material};
use maui::{ImageFrame, RenderImage};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lens {
    pub center: [f32; 2],
    pub half: [f32; 2],
    pub radius: f32,
}

impl Lens {
    pub fn full(w: f32, h: f32, r: f32) -> Self {
        let half = [w * 0.5, h * 0.5];
        Self {
            center: half,
            half,
            radius: r.min(half[0]).min(half[1]),
        }
    }

    // Rounded box distance and its analytic gradient. Avoid four additional
    // distance evaluations per pixel, especially on the WebAssembly path.
    fn field(self, p: [f32; 2]) -> Field {
        let x = p[0] - self.center[0];
        let y = p[1] - self.center[1];
        let r = self.radius.clamp(0., self.half[0].min(self.half[1]));
        let qx = x.abs() - self.half[0] + r;
        let qy = y.abs() - self.half[1] + r;
        let (d, nx, ny) = if qx > 0. && qy > 0. {
            let d = (qx * qx + qy * qy).sqrt();
            (d, qx / d, qy / d)
        } else if qx > qy {
            (qx, 1., 0.)
        } else {
            (qy, 0., 1.)
        };
        Field {
            distance: d - r,
            normal: [nx.copysign(x), ny.copysign(y)],
        }
    }
}

#[derive(Clone, Copy)]
struct Field {
    distance: f32,
    normal: [f32; 2],
}

impl Field {
    fn union(self, b: Self, k: f32) -> Self {
        let delta = b.distance - self.distance;
        if delta >= k {
            return self;
        }
        if delta <= -k {
            return b;
        }
        let h = 0.5 + 0.5 * delta / k;
        let n: [f32; 2] = std::array::from_fn(|i| b.normal[i] + (self.normal[i] - b.normal[i]) * h);
        let length = (n[0] * n[0] + n[1] * n[1]).sqrt().max(0.0001);
        Self {
            distance: b.distance - delta * h - k * h * (1. - h),
            normal: [n[0] / length, n[1] / length],
        }
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct Paint {
    pub size: [f32; 2],
    pub scale: f32,
    pub glass: Glass,
    pub settings: GlassSettings,
    pub shapes: Vec<Lens>,
    pub spacing: f32,
    pub pressure: f32,
    pub fill: Option<(f32, bool, bool)>,
    pub pointer: Option<[f32; 2]>,
}

fn sq(x: f32) -> f32 {
    x * x
}
fn unit(v: f32) -> f32 {
    v.clamp(0., 1.)
}
pub(crate) const SHADOW: f32 = 9.;

impl Paint {
    // Pointer glints, tint and slider fill do not alter the optical map.
    // Preserve its image ID so the renderer also reuses the GPU texture.
    pub fn same_field(&self, other: &Self) -> bool {
        self.size == other.size
            && self.scale == other.scale
            && self.shapes == other.shapes
            && self.spacing == other.spacing
            && self.glass.refraction == other.glass.refraction
            && self.glass.magnification == other.glass.magnification
    }

    #[cfg(test)]
    fn render(&self) -> Option<(Arc<RenderImage>, Option<maui::BackdropFilter>)> {
        self.render_with_field(None)
    }
    pub fn render_with_field(
        &self,
        reuse: Option<&maui::BackdropFilter>,
    ) -> Option<(Arc<RenderImage>, Option<maui::BackdropFilter>)> {
        let [w, h] = self.size;
        if !(w > 0. && h > 0. && w.is_finite() && h.is_finite()) || self.shapes.is_empty() {
            return None;
        }
        // Bound individual allocations, including very large desktop windows.
        let scale = self.scale.min(2048. / (w.max(h) + 2. * SHADOW)).min(1.8);
        let (width, height) = (
            ((w + 2. * SHADOW) * scale).ceil() as u32,
            ((h + 2. * SHADOW) * scale).ceil() as u32,
        );
        if width == 0 || height == 0 {
            return None;
        }
        let mut data = Vec::with_capacity((width * height) as usize);
        let dx = (w + 2. * SHADOW) / width as f32;
        let dy = (h + 2. * SHADOW) / height as f32;

        let glass = self.glass;
        let bevel = (w.min(h) * 0.23).clamp(2., 14.);
        let extent = (bevel * glass.refraction
            + 0.5 * w.max(h) * (1. - 1. / glass.magnification).abs())
        .max(1.);
        let encode = |x: f32| (128. + 127. * (x / extent).clamp(-1., 1.)).round() as u8;
        let mut light = self.settings.light;
        let length = (sq(light[0]) + sq(light[1])).sqrt().max(0.01);
        light = light.map(|x| x / length);
        let dark = glass.material == Material::Regular;
        let solid = self.settings.reduce_transparency || self.settings.high_contrast;
        let mut field = (!solid && reuse.is_none()).then(|| Vec::with_capacity(data.capacity()));
        let tint = glass.tint;
        let tint_color = [tint.b * 255., tint.g * 255., tint.r * 255., 255.];
        let tint_weight = unit(tint.a) * if self.settings.high_contrast { 0.4 } else { 1. };
        let base = if solid {
            [51., 39., 30., 255.]
        } else if dark {
            [63., 40., 25., 126.]
        } else {
            [255., 255., 255., 22.]
        };
        let tint = mix(base, tint_color, tint_weight);
        let zoom = 1. - 1. / glass.magnification;
        let sample_x = |col: u32| (col as f32 + 0.5) * dx - SHADOW;
        // A single rounded panel has a flat interior. Its color is constant
        // across a scanline and its refraction is separable into x and y.
        // Leave the bevel, shadows, pointer lighting and fused shapes to the
        // signed-distance shader below.
        let lens = self.shapes[0];
        let inset = bevel.max(1.1 + 0.7 / scale);
        let interior = lens.half[0] - lens.radius.max(inset);
        let left = ((lens.center[0] - interior + SHADOW) / dx).ceil() as u32;
        let right = (((lens.center[0] + interior + SHADOW) / dx) as u32).min(width);
        let flat =
            self.shapes.len() == 1 && self.pointer.is_none() && self.fill.is_none() && left < right;
        let zoom_x = if flat && field.is_some() {
            (left..right)
                .map(|col| encode((w * 0.5 - sample_x(col)) * zoom))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        for row in 0..height {
            let y = (row as f32 + 0.5) * dy - SHADOW;
            let local_y = (h * 0.5 - y) * zoom;
            let face = flat && (y - lens.center[1]).abs() <= lens.half[1] - inset;
            let mut col = 0;
            while col < width {
                if face && col == left {
                    let shine = if solid {
                        0.
                    } else {
                        (0.035 * unit(1. - y / h) + 0.075 * self.pressure) * glass.shine
                    };
                    let pixel = mix(tint, [255.; 4], unit(shine)).map(|v| v as u8);
                    data.resize(data.len() + (right - left) as usize, pixel);
                    if let Some(map) = &mut field {
                        let y = encode(local_y);
                        map.extend(zoom_x.iter().map(|&x| [255, y, x, 255]));
                    }
                    col = right;
                    continue;
                }
                let x = sample_x(col);
                col += 1;
                let p = [x, y];
                let mut f = self.shapes[0].field(p);
                for lens in &self.shapes[1..] {
                    f = f.union(lens.field(p), self.spacing);
                }
                let d = -f.distance;
                let [nx, ny] = f.normal;
                let coverage = unit(0.5 + d * scale);
                let shadow = unit(1. + (d + ny * 3.) / SHADOW);
                let shadow_alpha = 64. * sq(shadow);
                if coverage == 0. {
                    if let Some(map) = &mut field {
                        map.push([0, 128, 128, 0]);
                    }
                    data.push([12, 6, 3, shadow_alpha as u8]);
                    continue;
                }
                // A circular cap bends light inward. Smooth the transition to the
                // flat face of the lens so the interior remains undistorted.
                let slope = unit(1. - d / bevel);
                if let Some(map) = &mut field {
                    let bend = (1. - (1. - sq(slope)).sqrt()) * bevel * glass.refraction;
                    let local_x = (w * 0.5 - x) * zoom;
                    // The map carries optical coefficients only. The renderer samples
                    // the actual scene on the GPU, including text, images and live controls.
                    map.push([
                        (255. * (1. - 0.94 * sq(slope))) as u8,
                        encode(local_y - ny * bend),
                        encode(local_x - nx * bend),
                        (coverage * 255.) as u8,
                    ]);
                }
                let mut color = tint;
                if let Some((fraction, vertical, rtl)) = self.fill {
                    let (at, span) = if vertical {
                        (h - y, h)
                    } else if rtl {
                        (w - x, w)
                    } else {
                        (x, w)
                    };
                    let filled = unit(0.5 + (span * fraction - at) * scale);
                    color = mix(color, [255., 252., 250., 255.], 0.93 * filled);
                }
                let spec = nx * light[0] + ny * light[1];
                let reflect = sq(sq(spec));
                let edge = unit(1. - d / (1.1 + 0.7 / scale));
                let fresnel = sq(slope) * (0.075 + 0.26 * reflect);
                let glint = (0.32 + 0.66 * reflect) * edge + fresnel;
                let mut shine = if solid {
                    edge * 0.42
                } else {
                    (glint + 0.035 * unit(1. - y / h) + 0.075 * self.pressure) * glass.shine
                };
                if let Some([a, b]) = self.pointer
                    && !solid
                {
                    let r2 = sq(x - a) + sq(y - b);
                    shine +=
                        (0.18 + 0.18 * self.pressure) * sq(unit(1. - r2 / 12600.)) * glass.shine;
                }
                color = mix(color, [255.; 4], unit(shine));
                let alpha = coverage * color[3] + (1. - coverage) * shadow_alpha;
                let weight = coverage * color[3] / alpha.max(0.001);
                data.push([
                    (color[0] * weight) as u8,
                    (color[1] * weight) as u8,
                    (color[2] * weight) as u8,
                    alpha as u8,
                ]);
            }
        }
        let frame =
            ImageFrame::from_bgra(width, height, data.into_flattened(), Default::default()).ok()?;
        let filter = if !solid {
            let texture = if let Some(reuse) = reuse {
                reuse.field.clone()
            } else {
                let map = ImageFrame::from_bgra(
                    width,
                    height,
                    field?.into_flattened(),
                    Default::default(),
                )
                .ok()?;
                Arc::new(RenderImage::from_frames([map]))
            };
            Some(maui::BackdropFilter {
                field: texture,
                displacement: maui::px(extent),
                blur: maui::px(glass.blur),
                dispersion: glass.dispersion,
            })
        } else {
            None
        };
        Some((Arc::new(RenderImage::from_frames([frame])), filter))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joins_have_a_smooth_neck_only_inside_the_spacing() {
        let a = Lens::full(40., 40., 20.);
        let b = Lens {
            center: [64., 20.],
            ..a
        };
        let a = a.field([42., 20.]);
        let b = b.field([42., 20.]);
        assert_eq!(a.union(b, 0.).distance, 2.);
        assert!(a.union(b, 14.).distance < 0.);
        assert_eq!(a.union(b, 14.).normal, [0., 0.]);
    }

    fn circle() -> Paint {
        Paint {
            size: [41., 41.],
            scale: 1.,
            glass: Glass::clear().magnification(1.),
            settings: GlassSettings::default(),
            shapes: vec![Lens::full(41., 41., 20.5)],
            spacing: 0.,
            pressure: 0.,
            fill: None,
            pointer: None,
        }
    }

    fn pixel(image: &RenderImage, x: usize, y: usize) -> [u8; 4] {
        let stride = image.size(0).width.0 as usize;
        let start = ((y + SHADOW as usize) * stride + x + SHADOW as usize) * 4;
        image.as_bytes(0).unwrap()[start..start + 4]
            .try_into()
            .unwrap()
    }

    #[test]
    fn refraction_points_inward_at_each_edge_and_leaves_the_center_still() {
        let filter = circle().render().unwrap().1.unwrap();
        let map = &filter.field;
        assert_eq!(pixel(map, 20, 20), [255, 128, 128, 255]);
        assert_eq!(pixel(map, 0, 0)[3], 0);
        assert!(pixel(map, 0, 20)[2] > 128);
        assert!(pixel(map, 40, 20)[2] < 128);
        assert!(pixel(map, 20, 0)[1] > 128);
        assert!(pixel(map, 20, 40)[1] < 128);
    }

    #[test]
    fn accessibility_modes_draw_an_opaque_surface_and_skip_backdrop_sampling() {
        for (high_contrast, reduce_transparency) in [(true, false), (false, true)] {
            let mut paint = circle();
            paint.settings.high_contrast = high_contrast;
            paint.settings.reduce_transparency = reduce_transparency;
            let (surface, filter) = paint.render().unwrap();
            assert!(filter.is_none());
            assert_eq!(pixel(&surface, 20, 20)[3], 255);
        }
    }

    #[test]
    fn panel_interior_matches_the_full_distance_field() {
        for scale in [1., 1.5, 2.] {
            let mut paint = Paint {
                scale,
                size: [232.5, 151.],
                glass: Glass::regular().tint(maui::rgba(0x0142aa17)),
                shapes: vec![Lens::full(232.5, 151., 24.)],
                ..circle()
            };
            let (surface, map) = paint.render().unwrap();
            // A distant pointer forces the general path with zero extra light.
            paint.pointer = Some([-500., -500.]);
            let (reference, reference_map) = paint.render().unwrap();
            assert!(surface.as_bytes(0) == reference.as_bytes(0));
            assert!(map.unwrap().field.as_bytes(0) == reference_map.unwrap().field.as_bytes(0));
        }
    }

    #[test]
    fn highlight_tracks_pointer_without_changing_refraction() {
        let mut paint = circle();
        let (resting, before) = paint.render().unwrap();
        let previous = paint.clone();
        paint.pointer = Some([20., 20.]);
        assert!(paint.same_field(&previous));
        let (lit, after) = paint.render_with_field(before.as_ref()).unwrap();
        assert!(Arc::ptr_eq(
            &before.as_ref().unwrap().field,
            &after.as_ref().unwrap().field
        ));
        paint.glass = paint.glass.refraction(0.);
        assert!(!paint.same_field(&previous));
        assert!(pixel(&lit, 20, 20)[3] > pixel(&resting, 20, 20)[3]);
        assert_eq!(
            before.unwrap().field.as_bytes(0),
            after.unwrap().field.as_bytes(0)
        );
    }
}
