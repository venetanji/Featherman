// Dimensions are in map pixels. The roof recedes toward the north. A small
// change in viewing angle reveals the side walls as the flock flies past.
use crate::{gpu::Draw, v, V};
type Point = [f32; 3];
struct Shop<'a> {
    draw: &'a mut Draw,
    center: V,
    zoom: f32,
    yaw: f32,
}
impl Shop<'_> {
    fn quad(&mut self, corners: [Point; 4], paint: u32, art: Option<[f32; 4]>) {
        let projected = corners.map(|[x, y, z]| {
            let offset = v(x - y * self.yaw, y * 0.44 + x * self.yaw * 0.22 - z + 49.);
            let p = self.center + offset * self.zoom;
            [
                p.x,
                p.y,
                110. + (z * 0.44 + y + x * self.yaw) * self.zoom,
                0.,
            ]
        });
        let uv = art.map(|[l, t, r, b]| [v(l, t), v(r, t), v(r, b), v(l, b)]);
        for idx in [[0, 1, 2], [0, 2, 3]] {
            self.draw.shop_face(
                idx.map(|i| projected[i]),
                paint,
                uv.map(|a| idx.map(|i| a[i])),
            );
        }
    }
    fn block(&mut self, bounds: [f32; 6], colors: [u32; 3]) {
        let [l, b, r, f, z, h] = bounds;
        self.quad(
            [[l, b, h], [r, b, h], [r, f, h], [l, f, h]],
            colors[0],
            None,
        );
        self.quad(
            [[l, f, h], [r, f, h], [r, f, z], [l, f, z]],
            colors[1],
            None,
        );
        for x in [l, r] {
            self.quad(
                [[x, b, h], [x, f, h], [x, f, z], [x, b, z]],
                colors[2],
                None,
            );
        }
    }
}
pub fn draw(d: &mut Draw, p: V, zoom: f32) {
    let half = d.size * 0.5;
    if ((p - half).abs() - half).max() > 220. * zoom {
        return;
    }
    let yaw = 0.18 + 0.22 * ((p.x - half.x) / half.x).clamp(-1., 1.);
    let mut shop = Shop {
        draw: d,
        center: p,
        zoom,
        yaw,
    };
    shop.block(
        [-129., -75., 129., 83., 0., 8.],
        [0xffe0a2, 0xbc7760, 0x984a43],
    );
    shop.block(
        [-111., -65., 111., 48., 8., 94.],
        [0xffe19b, 0xffc740, 0xd67a2b],
    );
    shop.block(
        [-87., 49., 87., 66., 6., 10.],
        [0xffefe0, 0xea9375, 0x914840],
    );
    shop.block(
        [-90., -37., 90., 49., 11., 84.],
        [0xfff2b6, 0xffd44e, 0xcb6727],
    );
    // Preserve the painted window, the OPEN placard and the hand lettering.
    shop.quad(
        [
            [-59., 50., 56.],
            [59., 50., 56.],
            [59., 50., 11.],
            [-59., 50., 11.],
        ],
        0,
        Some([84., 181., 200., 224.]),
    );
    for x in [-103., 95.] {
        shop.block(
            [x, 49., x + 8., 55., 8., 89.],
            [0xffe5a2, 0xfff4da, 0xcb7542],
        );
    }
    shop.block(
        [-122., -75., 122., 54., 82., 96.],
        [0xffb437, 0xe03638, 0xae2a34],
    );
    shop.block(
        [-122., -75., 122., 51., 96., 136.],
        [0xffb137, 0xff8703, 0xce5319],
    );
    shop.quad(
        [
            [-121., 52., 136.],
            [121., 52., 136.],
            [121., 52., 95.],
            [-121., 52., 95.],
        ],
        0,
        Some([14., 89., 267., 139.]),
    );
    shop.quad(
        [
            [-121., -74., 137.],
            [121., -74., 137.],
            [121., 50., 137.],
            [-121., 50., 137.],
        ],
        0,
        Some([14., 16., 267., 73.]),
    );
    // Nine canvas panels, each with a projecting, chamfered hem.
    for i in 0..9 {
        let x = (i as f32 - 4.5) * 18.;
        let a = x * 0.87;
        let b = (x + 18.) * 0.87;
        let red = i % 2 == 1;
        shop.quad(
            [
                [a, 54., 92.],
                [b, 54., 92.],
                [x + 18., 91., 75.],
                [x, 91., 75.],
            ],
            if red { 0xf44c42 } else { 0xfffae9 },
            None,
        );
        let c = if red { 0xcd2433 } else { 0xffdeca };
        for (l, r, z1, z2) in [
            (0., 4., 70., 66.),
            (4., 14., 66., 66.),
            (14., 18., 66., 70.),
        ] {
            shop.quad(
                [
                    [x + l, 91., 75.],
                    [x + r, 91., 75.],
                    [x + r, 91., z2],
                    [x + l, 91., z1],
                ],
                c,
                None,
            );
        }
    }
    for x in [-103., 103.] {
        shop.block(
            [x - 11., 56., x + 11., 76., 8., 25.],
            [0x73343a, 0xe95438, 0x972d2e],
        );
        for (dx, z, w) in [(-9., 32., 12.), (9., 34., 11.), (0., 47., 14.)] {
            let cx = x + dx;
            let top = [cx - 3., 68., z + w];
            let bottom = [cx, 68., z - w];
            let point = |i: f32| [cx + w * i.cos(), 68. + w * i.sin(), z];
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::FRAC_PI_3;
                let l = point(a);
                let r = point(a + std::f32::consts::FRAC_PI_3);
                for (tip, c) in [
                    (top, if i < 2 { 0x43af64 } else { 0x87d453 }),
                    (bottom, 0x287555),
                ] {
                    shop.quad([l, r, tip, tip], c, None);
                }
            }
        }
    }
}
