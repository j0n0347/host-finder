extern crate pnet;

use std::net::Ipv4Addr;

use clap::Parser;
use pnet::datalink::{self, NetworkInterface};
use pnet::packet::icmp::echo_reply::MutableEchoReplyPacket;
use pnet::packet::icmp::echo_request::MutableEchoRequestPacket;
use pnet::packet::icmp::{IcmpPacket, IcmpTypes};
use pnet::packet::ip::IpNextHeaderProtocols;
use pnet::packet::{self, icmp, Packet};
use pnet::transport;
use pnet::transport::TransportChannelType::Layer4;
use pnet::transport::TransportProtocol::Ipv4;

#[derive(Parser, Debug)]
pub struct Cli {
    interface_name: String,
}

fn main() {
    let args = Cli::parse();

    let interface_name = args.interface_name;
    // println!("{}", interface_name);
    let interface_name_match = |iface: &NetworkInterface| iface.name == interface_name;

    let interfaces: Vec<NetworkInterface> = datalink::interfaces();

    let interface = interfaces
        .into_iter()
        .filter(interface_name_match)
        .next()
        .expect("uanble to find interface");

    // let protocol = Layer3(IpNextHeaderProtocols::Test1);
    let protocol = Layer4(Ipv4(IpNextHeaderProtocols::Icmp));

    let (mut tx, mut rx) = match transport::transport_channel(4096, protocol) {
        Ok((tx, rx)) => (tx, rx),
        Err(e) => panic!("Error creating channel {}", e),
    };

    let destination_ip = Ipv4Addr::new(8, 8, 8, 8);

    let icmp_code = icmp::IcmpCode::new(0);
    let icmp_identifier = 0x1234;
    let icmp_sequence_number = 1;

    let mut buffer = [0u8; 64];

    // Create an ICMP Echo Request packet
    let mut sent_packet = MutableEchoReplyPacket::new(&mut buffer).unwrap();
    sent_packet.set_icmp_type(icmp::IcmpTypes::EchoRequest);
    sent_packet.set_icmp_code(icmp_code);
    sent_packet.set_identifier(icmp_identifier);
    sent_packet.set_sequence_number(icmp_sequence_number);

    // Compute the checksum
    let checksum_value = packet::util::checksum(&sent_packet.packet()[..], 1);
    sent_packet.set_checksum(checksum_value);

    match tx.send_to(sent_packet, std::net::IpAddr::V4(destination_ip)) {
        Ok(_) => println!("packet sent successfully"),
        Err(e) => panic!("unable to send packet"),
    }

    let mut iter = pnet::transport::icmp_packet_iter(&mut rx);

    for i in 0..4 {
        match iter.next() {
            Ok((packet, addr)) => {
                // extract payload from packet
                let packet = packet.packet();
                println!("Packet found: {:?}", packet.len());

                // create icmp packet and send
                let destination_ip = Ipv4Addr::new(8, 8, 8, 8);

                let mut buffer = [0u8; 64];

                // Create an ICMP Echo Request packet
                let mut sent_packet = MutableEchoReplyPacket::new(&mut buffer).unwrap();

                tx.send_to(sent_packet, std::net::IpAddr::V4(destination_ip))
                    .expect("error sending packet");
                let icmp_packet = IcmpPacket::new(packet);
                if let Some(icmp_packet) = icmp_packet {
                    match icmp_packet.get_icmp_type() {
                        IcmpTypes::EchoRequest => {
                            println!("received is a echo request?");
                        }
                        IcmpTypes::EchoReply => {
                            println!("received is a reply?");
                            let mut vec = [0u8; 64];
                            let mut new_packet = MutableEchoRequestPacket::new(&mut vec).unwrap();

                            new_packet.set_icmp_type(icmp::IcmpTypes::EchoRequest);
                            new_packet.set_icmp_code(icmp_code);
                            new_packet.set_identifier(icmp_identifier);
                            new_packet.set_sequence_number(icmp_sequence_number);

                            let checksum_value =
                                packet::util::checksum(&new_packet.packet()[..], 1);
                            new_packet.set_checksum(checksum_value);

                            match tx.send_to(new_packet, std::net::IpAddr::V4(destination_ip)) {
                                Ok(_) => println!("succefful reply sent"),
                                Err(_) => println!("Unable  to send reply"),
                            };
                            continue;
                        }
                        _ => {
                            println!("no packet found")
                        }
                    }
                }
            }
            Err(_) => panic!("Error has occured in iterator"),
        }
    }
}
