use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

fn main() {
    //create_test_file();

    let input_path = "input";
    let output_path = "output";
    create_output_file(input_path, output_path);
}

fn write_new_line(output_file: &mut File) {
    output_file.write_all(&[10u8]).unwrap();
}

fn write_space(output_file: &mut File) {
    output_file.write_all(&[32u8]).unwrap();
}

#[allow(unused)]
fn create_test_file() {
    let mut file = File::create(Path::new("test")).unwrap();
    let buf = &[63u8; 32];
    // b"@@@@@@@@@@"
    std::io::Write::write_all(&mut file, buf).unwrap();
}

fn create_output_file(input_path: &str, output_path: &str) {
    let mut input = File::open(input_path).unwrap();
    let mut output = File::create(output_path).unwrap();

    let mut buf = Vec::new();
    input.read_to_end(&mut buf).unwrap();

    let mut result = Vec::new();
    for byte in buf {
        result.push(format!("{:02X}", byte));
    }

    let mut i = 0;
    for hex in result {
        if i != 0 && i % 8 == 0 && i % 16 != 0 {
            write_space(&mut output);
            write_space(&mut output);
        } else if i != 0 && i % 16 == 0 {
            write_new_line(&mut output);
        }
        output.write_all(hex.as_bytes()).unwrap();

        i += 1;

        if i % 16 == 0 {
            continue;
        }
        write_space(&mut output);
    }
}
