//! A service validates host records. It collects every field error into `ManyErrors`, prints a tree, and logs one line per error.

use std::{
    net::{AddrParseError, IpAddr},
    num::ParseIntError,
};

use errortools::{ErrorExt, Json, ManyErrors, ResultExt, Tree, WithContext};

#[derive(Debug, thiserror::Error)]
enum Problem {
    #[error("must not be empty")]
    Empty,
    #[error("not an IP address")]
    Address(#[source] AddrParseError),
    #[error("not a port")]
    Port(#[source] ParseIntError),
}

type FieldError = WithContext<&'static str, Problem>;

struct HostRecord {
    name: &'static str,
    address: &'static str,
    port: &'static str,
}

const HOSTS: [HostRecord; 3] = [
    HostRecord {
        name: "web-1",
        address: "10.0.0.5",
        port: "8080",
    },
    HostRecord {
        name: "web-2",
        address: "10.0.0.300",
        port: "80a",
    },
    HostRecord {
        name: "",
        address: "10.0.1.7",
        port: "70000",
    },
];

fn validate(host: &HostRecord) -> ManyErrors<FieldError, String> {
    let mut errors = ManyErrors::default();

    if host.name.is_empty() {
        errors.push(WithContext::new("name", Problem::Empty));
    }
    errors.check(
        host.address
            .parse::<IpAddr>()
            .map_err(Problem::Address)
            .with_context("address"),
    );
    errors.check(
        host.port
            .parse::<u16>()
            .map_err(Problem::Port)
            .with_context("port"),
    );

    errors
}

fn main() {
    let mut errors = ManyErrors::default();
    for (index, host) in HOSTS.iter().enumerate() {
        errors.push_group(format!("host {index}"), validate(host));
    }

    println!("{}", errors.formatted::<Tree>());
    println!();
    println!("{}", errors.one_line());
    println!();
    for error in errors.leaves() {
        println!("{}", error.formatted::<Json>());
    }
}
