use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};

fn main() {
    //create_test_file();

    let input_path = "input";
    let output_path = "output";
    create_output_file(input_path, output_path);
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
