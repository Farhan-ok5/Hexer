use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};

fn main() {
    //create_test_file();

    let input_path = "input";
    let output_path = "output";
    create_output_file(input_path, output_path);

    let result = diff("output1", "output2");
    for i in result {
        println!("Index: {}, Diff: {}", i.0, i.1);
    }

    create_diff_file("output1", "output2", "diff", "diff_view");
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

fn diff(input1: &str, input2: &str) -> BTreeMap<u32, u8> {
    let f1 = File::open(input1).unwrap();
    let f2 = File::open(input2).unwrap();

    let mut reader1 = BufReader::new(f1);
    let mut reader2 = BufReader::new(f2);

    let mut chunk1 = [0u8; 8192];
    let mut chunk2 = [0u8; 8192];

    let mut result = Vec::new();

    loop {
        let bytes_read1 = reader1.read(&mut chunk1).unwrap();
        if bytes_read1 == 0 {
            break;
        }
        let bytes_read2 = reader2.read(&mut chunk2).unwrap();
        if bytes_read2 == 0 {
            break;
        }

        for i in 0..bytes_read1.min(bytes_read2) {
            result.push(chunk1[i].abs_diff(chunk2[i]));
        }
    }

    let mut diff = BTreeMap::new();

    for (i, item) in (0..).zip(result.iter()) {
        if *item != 0 {
            diff.insert(i, *item);
        }
    }

    diff
}

#[allow(unused)]
fn create_diff_file(input1: &str, input2: &str, output_path: &str, view_path: &str) {
    let f1 = File::open(input1).unwrap();
    let f2 = File::open(input2).unwrap();
    let output = File::create(output_path).unwrap();

    let mut reader1 = BufReader::new(f1);
    let mut reader2 = BufReader::new(f2);
    let mut writer = BufWriter::new(output);

    let mut chunk1 = [0u8; 8192];
    let mut chunk2 = [0u8; 8192];

    loop {
        let bytes_read1 = reader1.read(&mut chunk1).unwrap();
        if bytes_read1 == 0 {
            break;
        }
        let bytes_read2 = reader2.read(&mut chunk2).unwrap();
        if bytes_read2 == 0 {
            break;
        }

        for i in 0..bytes_read1.min(bytes_read2) {
            let diff = &[chunk1[i].abs_diff(chunk2[i])];
            writer.write_all(diff);
        }
    }

    writer.flush();

    create_output_file(output_path, view_path);
}
