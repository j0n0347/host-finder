extern crate pnet;

use clap::Parser;
use pnet::packet::icmp::echo_request::MutableEchoRequestPacket;
use pnet::packet::icmp::{IcmpPacket, IcmpTypes};
use pnet::packet::ip::IpNextHeaderProtocols;
use pnet::packet::{self, icmp, Packet};
use pnet::transport;
use pnet::transport::TransportChannelType::Layer4;
use pnet::transport::TransportProtocol::Ipv4;
use std::net::Ipv4Addr;
use anyhow::Result;
use std::time::Duration;

#[derive(Parser, Debug)]
pub struct Cli {
    address: String,
}

struct PingResult
{
    success: i32,
    failure: i32,
}

fn create_icmp_packet() -> MutableEchoRequestPacket<'static> {
    let buffer = [0u8; 64];
    let mut new_packet =
        MutableEchoRequestPacket::owned(buffer.to_vec()).expect("error creating icmp packet");

    let icmp_identifier = 0x1234;
    let icmp_sequence_number = 1;

    new_packet.set_icmp_type(icmp::IcmpTypes::EchoRequest);
    new_packet.set_identifier(icmp_identifier);
    new_packet.set_sequence_number(icmp_sequence_number);

    // Compute the checksum
    let checksum_value = packet::util::checksum(&new_packet.packet()[..], 1);
    new_packet.set_checksum(checksum_value);
    new_packet
}

// will need to eventually address to ping
pub async fn ping_address(address: &Ipv4Addr) -> Result<bool>{
    let protocol = Layer4(Ipv4(IpNextHeaderProtocols::Icmp));

    let (mut tx, mut rx) = match transport::transport_channel(4096, protocol) {
        Ok((tx, rx)) => (tx, rx),
        Err(e) => panic!("Error creating channel {}", e),
    };
    let new_packet = create_icmp_packet();

    tx.send_to(new_packet, std::net::IpAddr::V4(*address))
        .expect("error sending frist packet");

    let mut iter = pnet::transport::icmp_packet_iter(&mut rx);

    let mut result = PingResult {success: 0, failure: 0};

    for _ in 0..4 {
        match iter.next_with_timeout(Duration::from_secs(1)) {
            Ok(Some((packet, addr))) => {
                let packet = packet.packet();
                let icmp_packet = IcmpPacket::new(packet);
                if let Some(icmp_packet) = icmp_packet {
                    match icmp_packet.get_icmp_type() {
                        IcmpTypes::EchoReply => {
                            println!(
                                "Packet received from {}, size is {} type: {:?}",
                                addr,
                                icmp_packet.packet().len(),
                                icmp_packet.get_icmp_type()
                            );
                            result.success += 1;
                            // thread::sleep(Duration::from_secs(1));

                            let new_packet = create_icmp_packet();

                            tx.send_to(&new_packet, addr).unwrap();
                            continue;
                        }
                        IcmpTypes::EchoRequest => {
                            result.success += 1;
                            println!("this shouldn't happen")
                        }
                        IcmpTypes::TimeExceeded => {
                            println!("time exceeded")
                        }
                        IcmpTypes::DestinationUnreachable => {
                            result.failure += 1;
                        }
                        _ => {
                            result.success += 1;
                            println!("no packet received");
                        }
                    }
                }
            }
            Ok(None) => result.failure += 1,
            Err(_) => println!("error matching ICMP packet"),
        }
    }

    if result.success > 0 {
        return Ok(true)
    } else {
        return Ok(false)
    }
}
