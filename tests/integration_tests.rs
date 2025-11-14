use assert_cmd::cargo;
use core::str;
use host_finder::{get_address_subnet, ping::ping_address};
use std::net::Ipv4Addr;

#[test]
fn main_function() {
    let mut cmd = cargo::cargo_bin_cmd!("main");

    let binding = cmd.write_stdin("1").assert().success();

    let output = binding.get_output();

    let stdout = str::from_utf8(&output.stdout).expect("Invalid UTF-8 output");

    let last_line = stdout.lines().last().expect("Output has not lines");

    let interfaces = pnet::datalink::interfaces();

    let interface = &interfaces[1];

    let network = interface.ips[0];

    let (address, prefix) = get_address_subnet(&network);

    let len = last_line.len();

    let start_index = len - 6;

    assert_eq!(last_line[start_index..], format!("is up!"));
}

#[tokio::test]
async fn ping_address_test() {
    let address = Ipv4Addr::new(10, 0, 2, 15);

    let result = ping_address(&address).await.unwrap();
    assert_eq!(result, true);
}
