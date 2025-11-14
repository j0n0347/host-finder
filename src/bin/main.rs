use anyhow::{Ok, Result};
use clap::Parser;
use pnet::datalink;
use std::{io, net::Ipv4Addr, sync::Arc, time::Duration};
use tokio::{self, sync::Semaphore};

use host_finder::{calculate_hosts, get_address_subnet, ping::ping_address, populate_addresses};

#[derive(Parser, Debug)]
pub struct Cli {
    address: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut selection = String::new();
    println!("Select interface to scan network:");
    let interfaces = datalink::interfaces();
    for (i, interface) in interfaces.iter().enumerate() {
        println!("-{}: {}", i, interface.name);
    }

    io::stdin()
        .read_line(&mut selection)
        .expect("Failed to read line");

    let parsed = selection
        .trim()
        .parse::<usize>()
        .expect("Input not an integer");

    let interface = &interfaces[parsed];
    println!("Selected {}", &interface);

    let network = interface.ips[0];
    let (address, prefix) = get_address_subnet(&network);

    println!("{} {}", address, prefix);

    let addresses = populate_addresses(&address, &prefix);

    let mut handles = vec![];

    let semaphore = Arc::new(Semaphore::new(3));
    for address in addresses.iter() {
        let address = address.clone();

        let semaphore = Arc::clone(&semaphore);

        let handle = tokio::spawn(async move {
            let permit = semaphore.acquire().await.unwrap();
            let result = ping_address(&address).await.unwrap();
            match result {
                true => println!("{} is up!", address),
                false => println!("{} is down", address),
            }
            drop(permit);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    Ok(())
}
