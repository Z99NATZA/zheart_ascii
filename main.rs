fn main() {
    let size = 100;
    let size2 = (size - 1) as f32;
    let r: f32 = 0.4;
    let mut t: f32 = 0.5;
    let chars = b" .:-+*#%@";

    loop {
        let mut zb = [f32::NEG_INFINITY; 100 * 40];

        for row in 0..size {
            for col in 0..size {
                let x = ((col as f32 / size2) - 0.5) * 1.2;
                let y = (0.5 - (row as f32 / size2)) * 1.2;
                let a = 1.2 * y - ((2.0 * x.abs()) / 3.0);
                let inside = r.powi(2) - x.powi(2) - a.powi(2);

                if inside >= 0.0 {
                    let z = inside.sqrt() / (2.0 - y);
                    let mut zp = -z;

                    while zp < z {
                        let xr = x * t.cos() - zp * t.sin();
                        let zr = x * t.sin() + zp * t.cos();
                        zp = zp + (z / 12.0);
                        let p = 1.0 + zr / 2.0;
                        let ux = ((xr * p + 0.5) * 80.0 + 10.0).round() as i32;
                        let uy = ((-y * p + 0.5) * 39.0 + 2.0).round() as i32;

                        if (0..100).contains(&ux) && (0..40).contains(&uy) {
                            let i = 100 * uy as usize + ux as usize;
                            zb[i] = zb[i].max(zr);
                        }
                    }
                }
            }
        }

        let mut d: [u8; 100 * 40] = [b' '; 100 * 40];
        let valid: Vec<f32> = zb.iter()
            .copied()
            .filter(|z| z.is_finite())
            .collect();
        let zmin = valid.iter().copied().reduce(f32::min).unwrap_or(0.0);
        let zmax = valid.iter().copied().reduce(f32::max).unwrap_or(0.0);

        for row in 0..40 {
            for col in 0..100 {
                let i = 100 * row + col;
                if zb[i].is_finite() {
                    let range = zmax - zmin;
                    let k = if range >= 0.0 {
                        let a = zb[i] - zmin;
                        let b = a / range;
                        (b * 8.0).round() as usize
                    }
                    else {
                        0
                    };

                    d[i] = chars[k.min(8)];
                }
                else {
                    d[i] = b' ';
                }
            }
        }

        print!("\x1b[H");

        for row in 0..40 {
            let start = 100 * row;
            let end = start + 100;
            println!("{}", std::str::from_utf8(&d[start..end]).unwrap());
        }

        t += 0.008;
    }
}
