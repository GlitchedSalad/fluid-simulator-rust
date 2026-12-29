use crate::Particle;

// Render code
const W: usize = 100;
const H: usize = 40;
const CHARS: &[u8; 16] = b" '`-.|//,\\|\\_\\/;";

pub fn render(parts: &mut Vec<Particle>, walls: &mut Vec<Particle>) {
    let mut cells = [[0u8; W]; H];

    for p in parts {
        let x = p.pos.x as i32;
        let y = (p.pos.y / 2.0).floor() as i32;
        if x + 1 < W.try_into().unwrap() && x >= 0 {
            if y >= 0 && y + 1 < H.try_into().unwrap() {
                let x = x as usize;
                let y = y as usize;
                cells[y][x] |= 8;
                cells[y + 1][x] |= 2;
                cells[y][x + 1] |= 4;
                cells[y + 1][x + 1] |= 1;
            }
        }
    }

    let mut wl = [[false; W]; H];

    for w in walls {
        let x = w.pos.x as i32;
        let y = (w.pos.y / 2.0).floor() as i32;
        if x + 1 < W.try_into().unwrap() && x >= 0 {
            if y >= 0 && y + 1 < H.try_into().unwrap() {
                let x = x as usize;
                let y = y as usize;
                wl[y][x] = true;
            }
        }
    }

    let mut frame = String::from("\x1b[H");
    for i in 0..H {
        for j in 0..W {
            if wl[i][j] {
                frame.push('#');
            } else {
                frame.push(CHARS[cells[i][j] as usize] as char);
            }
        }
        frame.push('\n');
    }
    print!("{frame}");
}
