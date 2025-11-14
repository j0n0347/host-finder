extern crate pnet;

use std::net::IpAddr;

use clap::Parser;
use pnet::datalink::Channel::Ethernet;
use pnet::datalink::{self, NetworkInterface};
use pnet::packet::arp::ArpPacket;
use pnet::packet::ethernet::{EtherType, EtherTypes, EthernetPacket, MutableEthernetPacket};
use pnet::packet::icmp::{echo_reply, echo_request, IcmpPacket, IcmpTypes};
use pnet::packet::ip::{IpNextHeaderProtocol, IpNextHeaderProtocols};
use pnet::packet::ipv4::Ipv4Packet;
use pnet::packet::tcp::TcpPacket;
use pnet::packet::Packet;
use pnet::util::MacAddr;

#[derive(Parser, Debug)]
pub struct Cli {
    interface_name: String,
}


fn handle_tcp_packet(
    interface_name: &str,
    source: IpAddr,
    destination: IpAddr,
    packet: &[u8],
) {
    let tcp = TcpPacket::new(packet);
    if let Some(tcp) = tcp {
        println!(
            "[{}]: TCP Packet {}:{} > {}:{}; length: {}",
            interface_name,
            source, 
            tcp.get_source(),
            destination,
            tcp.get_destination(),
            packet.len()
        );
    } else {
        println!("[{}] Malformed TCP packet", interface_name);
    }
}

fn handle_icmp_packet(
    interface_name: &str,
    source: IpAddr,
    destination: IpAddr,
    packet: &[u8],
) {
    let icmp = IcmpPacket::new(packet);

    if let Some(icmp) = icmp {
        match icmp.get_icmp_type() {
            IcmpTypes::EchoReply => {
                let echo_reply_packet = echo_reply::EchoReplyPacket::new(packet).unwrap();
                println!(
                    "[{}] echo reply {} -> {} (seq={:?}, id={:?})",
                    interface_name,
                    source,
                    destination,
                    echo_reply_packet.get_sequence_number(),
                    echo_reply_packet.get_identifier(),
                )
            }
            IcmpTypes::EchoRequest => {
                let echo_request_packet = echo_request::EchoRequestPacket::new(packet).unwrap();
                println!(
                    "[{}] echo request {} -> {} (seq={:?}, id={:?})",
                    interface_name,
                    source,
                    destination,
                    echo_request_packet.get_sequence_number(),
                    echo_request_packet.get_identifier()
                )
            }
            _ => {
                println!(
                    "[{}] ICMP packet {} -> {} (type={:?})",
                    interface_name,
                    source,
                    destination,
                    icmp.get_icmp_type()
                )
            }
        }
    }
}


fn handle_transport_protocol(
    interface_name: &str,
    source: IpAddr,
    destination: IpAddr,
    protocol: IpNextHeaderProtocol,
    packet: &[u8],
) 
{
    match protocol {
        IpNextHeaderProtocols::Tcp =>
        {
            handle_tcp_packet(interface_name, source, destination, packet);
        }
        IpNextHeaderProtocols::Icmp => {
            handle_icmp_packet(interface_name,source,destination,packet);
        }
        _ => {
            println!("unhandled packet type {}", protocol);
        }
    }
}

fn handle_ipv4_packet(interface_name: &str, ethernet: &EthernetPacket){
    let header = Ipv4Packet::new(ethernet.payload());
    if let Some(header) = header {
        handle_transport_protocol(
            interface_name, 
            IpAddr::V4(header.get_source()), 
            IpAddr::V4(header.get_destination()), 
            header.get_next_level_protocol(), 
            header.payload()
        )
    }
}

fn handle_ipv6_packet(interface_name: &str, ethernet: &EthernetPacket){

}

fn handle_arp_packet(interface_name: &str, ethernet: &EthernetPacket) {
    let header = ArpPacket::new(ethernet.payload());
    if let Some(header) = header {
        println!(
            "[{}]: ARP packet: {}({}) > {}({}); operation: {:?}",
            interface_name,
            ethernet.get_source(),
            header.get_sender_proto_addr(),
            ethernet.get_destination(),
            header.get_target_proto_addr(),
            header.get_operation()
        );
    } else {
        println!("[{}]: Malformed ARP Packet", interface_name);
    }
}



fn handle_ethernet_frame(
    interface: &NetworkInterface,
    ethernet: &EthernetPacket
) {
    let interface_name = &interface.name[..];
    match ethernet.get_ethertype() {
        EtherTypes::Ipv4 => handle_ipv4_packet(interface_name, &ethernet),
        EtherTypes::Ipv6 => handle_ipv6_packet(interface_name, &ethernet),
        EtherTypes::Arp => handle_arp_packet(interface_name, &ethernet),
        _ => {
            println!("[{}]: Unknown packet: {} > {}; ethertype: {:?} length {}",
        interface_name,
        ethernet.get_source(),
        ethernet.get_destination(),
        ethernet.get_ethertype(),
        ethernet.packet().len()
        )
        }
    }

}

fn main() {
    let args = Cli::parse();

    let interface_name = args.interface_name;
    // println!("{}", interface_name);
    let interface_name_match = |iface: &NetworkInterface| iface.name == interface_name;

    let interfaces = datalink::interfaces();

    let interface = interfaces
        .into_iter()
        .filter(interface_name_match)
        .next()
        .expect("uanble to find interface");

    let (_, mut rx) = match datalink::channel(&interface, Default::default()) {
        Ok(Ethernet(tx, rx)) => (tx, rx),
        Ok(_) => panic!("Unhandled channel type"),
        Err(e) => panic!("An error occurred when creating the datalink channel {:?}",e),
    };

    loop {
        // let mut buffer = [0u8;1600];
        // let mut fake_ethernet_frame = MutableEthernetPacket::new(&mut buffer).unwrap();
        match rx.next() {
            Ok(packet) => {
                // let payload_offset;
                
                // if interface.is_loopback() {
                //     // may need to be changed
                //     payload_offset = 14;
                // } else {
                //     payload_offset = 0;
                // }
                // if packet.len() > payload_offset {
                //     let version = Ipv4Packet::new(&packet[payload_offset..])
                //         .unwrap()
                //         .get_version();
                //     if version == 4{
                //         fake_ethernet_frame.set_destination(MacAddr(0,0,0,0,0,0));
                //         fake_ethernet_frame.set_source(MacAddr(0,0,0,0,0,0));
                //         fake_ethernet_frame.set_ethertype(EtherTypes::Ipv4);
                //         fake_ethernet_frame.set_payload(&packet[payload_offset..]);
                //         handle_ethernet_frame(&interface, &fake_ethernet_frame.to_immutable());
                //         continue;
                //     }
                // }
                handle_ethernet_frame(&interface, &EthernetPacket::new(packet).unwrap())
            }
            Err(e) => {
                panic!("An error occured while reading: {}", e)
            }
        }
    }
}
