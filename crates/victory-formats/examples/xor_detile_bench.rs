//! Synthetic CPU detiling benchmark.
//! Run with `cargo run --release --locked -p victory-formats --example xor_detile_bench`.

use std::hint::black_box;
use std::time::Instant;
use victory_formats::texture::{Desc, Dimension, Layout, PipeConfig, Swizzle};

fn main() {
    const CASES: [(&str, Swizzle, u32, u32, u32, u32); 5] = [
        ("RGBA8 1024x1024", Swizzle::SW_64KB_R_X, 1024, 1024, 1, 4),
        ("BC7 1024x1024", Swizzle::SW_64KB_D_X, 1024, 1024, 4, 16),
        ("RGBA8 1023x255", Swizzle::SW_4KB_D_X, 1023, 255, 1, 4),
        ("RGBA8 63x49", Swizzle::SW_64KB_S_X, 63, 49, 1, 4),
        ("RGBA8 63x1", Swizzle::SW_4KB_S_X, 63, 1, 1, 4),
    ];
    for (name, swizzle, width, height, block, element_bytes) in CASES {
        let desc = Desc {
            dimension: Dimension::Tex2d,
            width,
            height,
            depth: 3,
            mips: 1,
            element_bytes,
            block,
            samples: 1,
            swizzle,
        };
        let mut layout = Layout::new(&desc).unwrap();
        layout.configure_xor(PipeConfig::Pipes32Packers8);

        let elements_w = width.div_ceil(block) as usize;
        let elements_h = height.div_ceil(block) as usize;
        let n = element_bytes as usize;
        let pitch = elements_w * n + 13;
        let mut output = vec![0xa5; pitch * elements_h];
        let input: Vec<u8> = (0..layout.size)
            .map(|index| index.wrapping_mul(0x517cc1b727220a95).rotate_right(17) as u8)
            .collect();
        let iterations = (2_097_152 / (elements_w * elements_h)).clamp(3, 8192);
        layout.detile(&input, 0, 2, &mut output, pitch, 0).unwrap();
        let samples: Vec<f64> = (0..5)
            .map(|_| {
                let start = Instant::now();
                for _ in 0..iterations {
                    layout
                        .detile(black_box(&input), 0, 2, black_box(&mut output), pitch, 0)
                        .unwrap();
                }
                start.elapsed().as_secs_f64() * 1000.0 / iterations as f64
            })
            .collect();

        for (y, row) in output.chunks_exact(pitch).enumerate() {
            for (x, actual) in row[..elements_w * n].chunks_exact(n).enumerate() {
                let address = layout.offset(0, x as u32, y as u32, 2).unwrap() as usize;
                assert_eq!(actual, &input[address..][..n], "{name} x={x} y={y}");
            }
            assert_eq!(row[elements_w * n..], [0xa5; 13], "{name} row={y}");
        }
        let mut checksum = 0u64;
        for byte in &output {
            checksum = checksum.rotate_left(7) ^ u64::from(*byte);
        }
        print!("{name}\t{checksum:016x}");
        for t in samples {
            print!("\t{t:.8}");
        }
        println!();
    }
}
