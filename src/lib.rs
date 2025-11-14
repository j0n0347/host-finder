use std::{array, net::Ipv4Addr, str::FromStr};

use pnet::ipnetwork::IpNetwork;
pub mod ping;

pub fn get_address_subnet(network: &IpNetwork) -> (Ipv4Addr, u32) {
    let s = network.to_string();
    let length = s.chars().count();
    let address_s = &s[..length - 3];
    let subnet_s = &s[length - 2..];

    let address = Ipv4Addr::from_str(address_s).expect("error creating address from string");
    let subnet: u32 = subnet_s.parse().expect("error creating subnet from string");
    (address, subnet)
}

pub fn calculate_hosts(prefix: &u32) -> i32 {
    let number: u32 = 32 - prefix;
    let base: i32 = 2;
    let number_of_hosts: i32 = base.pow(number) - 2;
    number_of_hosts
}

// will need to add better calculations for bigger subnets
// will only be used for /24 at the moment
pub fn populate_addresses(address: &Ipv4Addr, prefix: &u32) -> Vec<Ipv4Addr> {
    let number_of_hosts = calculate_hosts(prefix);
    let mut arr_address = address.octets();
    arr_address[3] = 0;
    let mut addresses: Vec<Ipv4Addr> = vec![];
    for i in 1..=20 {
        let mut new_address = arr_address;
        new_address[3] = (arr_address[3] as i32 + i) as u8;
        addresses.push(Ipv4Addr::from(new_address))
    }
    addresses
}

#[cfg(test)]
mod tests {
    use super::*;
    use pnet::ipnetwork::IpNetwork;
    use std::net::IpAddr;

    #[test]
    fn test_get_address_subnet() {
        let input = IpNetwork::new(
            IpAddr::V4(Ipv4Addr::from_str("10.0.2.15").unwrap()),
            "24".parse::<u8>().unwrap(),
        )
        .unwrap();
        assert_eq!(
            get_address_subnet(&input),
            (Ipv4Addr::new(10, 0, 2, 15), 24)
        )
    }

    #[test]
    fn test_calculate_hosts() {
        let input = 24;
        assert_eq!(calculate_hosts(&input), 254)
    }

    // #[test]
    // fn test_populate_addresses() {
    //     let address = Ipv4Addr::new(10, 0, 15, 2);
    //     let prefix = 24;
    //     let result = populate_addresses(&address, &prefix);
    //     assert_eq!(result.len(), 254);
    // }
}
