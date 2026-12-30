use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};

const INPUT: &str = "input.bin";
const OUTPUT: &str = "output.myHex";

const INPUT1: &str = "input1.myHex";
const INPUT2: &str = "input2.myHex";

fn main() {
    //create_test_file();

    create_output_file(INPUT, OUTPUT);

    let result = diff(INPUT1, INPUT2);
    for i in result {
        println!("Index: {}, Diff: {}", i.0, i.1);
    }

    create_diff_file(INPUT1, INPUT2, "diff.bin", "diff_view.myHex");
}

#[allow(unused)]
fn create_test_file() {
    let mut file = File::create(Path::new("test")).unwrap();
    let buf = &[63u8; 32];
    // b"@@@@@@@@@@"
    std::io::Write::write_all(&mut file, buf).unwrap();
}

fn create_output_file(input_path: &str, output_path: &str) {
    let input = File::open(input_path).unwrap();
    let output = File::create(output_path).unwrap();

    let mut reader = BufReader::new(input);
    let mut writer = BufWriter::new(output);

    let mut chunk = [0u8; 8192];
    let mut i: usize = 0;

    loop {
        let bytes_read = reader.read(&mut chunk).unwrap();
        if bytes_read == 0 {
            break;
        }

        for &byte in &chunk[..bytes_read] {
            if i != 0 && i % 16 == 0 {
                writer.write_all(b"\n").unwrap();
            } else if i != 0 && i % 8 == 0 {
                writer.write_all(b"   ").unwrap();
            } else if i != 0 {
                writer.write_all(b" ").unwrap();
            }

            write!(writer, "{:02X}", byte).unwrap();
            i += 1;
        }
    }

    writer.flush().unwrap();
}

fn diff(input1: &str, input2: &str) -> BTreeMap<usize, u8> {
    let input1_is_my_hex = input1.ends_with(".myHex");
    let input2_is_my_hex = input2.ends_with(".myHex");

    if input1_is_my_hex != input2_is_my_hex {
        panic!("Both inputs do not have the same filetype");
    }

    let mut index = 0usize;
    let mut diff_map = BTreeMap::new();

    if input1_is_my_hex {
        let text1 = std::fs::read_to_string(input1).unwrap();
        let text2 = std::fs::read_to_string(input2).unwrap();

        for (h1, h2) in text1.split_whitespace().zip(text2.split_whitespace()) {
            let b1 = u8::from_str_radix(h1, 16).unwrap();
            let b2 = u8::from_str_radix(h2, 16).unwrap();

            let d = b1.abs_diff(b2);
            if d != 0 {
                diff_map.insert(index, d);
            }
            index += 1;
        }
    } else {
        let mut reader1 = BufReader::new(File::open(input1).unwrap());
        let mut reader2 = BufReader::new(File::open(input2).unwrap());

        let mut chunk1 = [0u8; 8192];
        let mut chunk2 = [0u8; 8192];

        loop {
            let bytes_read1 = reader1.read(&mut chunk1).unwrap();
            let bytes_read2 = reader2.read(&mut chunk2).unwrap();
            let min_read = bytes_read1.min(bytes_read2);

            if min_read == 0 {
                break;
            }

            for i in 0..min_read {
                let d = chunk1[i].abs_diff(chunk2[i]);
                if d != 0 {
                    diff_map.insert(index + i, d);
                }
            }

            index += min_read;
        }
    }

    diff_map
}

fn create_diff_file(input1: &str, input2: &str, output_path: &str, view_path: &str) {
    let input1_is_my_hex = input1.ends_with(".myHex");
    let input2_is_my_hex = input2.ends_with(".myHex");

    if input1_is_my_hex != input2_is_my_hex {
        panic!("Both inputs do not have the same filetype");
    }

    let output = File::create(output_path).unwrap();
    let mut writer = BufWriter::new(output);

    if input1_is_my_hex {
        let text1 = std::fs::read_to_string(input1).unwrap();
        let text2 = std::fs::read_to_string(input2).unwrap();

        for (h1, h2) in text1.split_whitespace().zip(text2.split_whitespace()) {
            let b1 = u8::from_str_radix(h1, 16).unwrap();
            let b2 = u8::from_str_radix(h2, 16).unwrap();

            let diff = b1.abs_diff(b2);
            writer.write_all(&[diff]).unwrap();
        }
    } else {
        let mut reader1 = BufReader::new(File::open(input1).unwrap());
        let mut reader2 = BufReader::new(File::open(input2).unwrap());

        let mut chunk1 = [0u8; 8192];
        let mut chunk2 = [0u8; 8192];

        loop {
            let bytes_read1 = reader1.read(&mut chunk1).unwrap();
            let bytes_read2 = reader2.read(&mut chunk2).unwrap();
            let min_read = bytes_read1.min(bytes_read2);

            if min_read == 0 {
                break;
            }

            for i in 0..min_read {
                let diff = chunk1[i].abs_diff(chunk2[i]);
                writer.write_all(&[diff]).unwrap();
            }
        }
    }

    writer.flush().unwrap();

    create_output_file(output_path, view_path);
}
