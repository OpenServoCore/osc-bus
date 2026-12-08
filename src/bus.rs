//! The bus every verb connects to.

use anyhow::{Result, bail};
use osc_client::Id;
use osc_client::blocking::Client;
use osc_client::nusb::NusbPipe;
use osc_servo_abi::table::config::DEFAULT_RESPONSE_DEADLINE_US;

/// The adapter, the bus rate and the host's RESPONSE_DEADLINE, which the
/// adapter mirror and every addressed servo take.
#[derive(clap::Args, Debug, Clone)]
pub(crate) struct Bus {
    /// Wire baud, or `auto` to find the bus by ENUM probe.
    #[arg(short, long, global = true, default_value = "auto")]
    pub(crate) baud: String,
    /// RESPONSE_DEADLINE in us, set on the adapter and on each addressed
    /// servo that differs.
    #[arg(long, global = true, default_value_t = DEFAULT_RESPONSE_DEADLINE_US)]
    pub(crate) deadline: u16,
    /// USB serial number of the adapter to use, as `osc-bus adapters` lists
    /// it; the first adapter found by default.
    #[arg(long, global = true, value_name = "SERIAL")]
    pub(crate) adapter: Option<String>,
}

/// Which adapter a verb opens.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Adapter<'a> {
    First,
    Serial(&'a str),
}

impl Bus {
    pub(crate) fn adapter(&self) -> Adapter<'_> {
        match &self.adapter {
            Some(serial) => Adapter::Serial(serial),
            None => Adapter::First,
        }
    }

    /// Claim the chosen adapter.
    pub(crate) fn open(&self) -> Result<NusbPipe> {
        Ok(match self.adapter() {
            Adapter::First => NusbPipe::open()?,
            Adapter::Serial(serial) => NusbPipe::open_serial(serial)?,
        })
    }
}

/// Connect at the bus rate and bring the adapter and `ids` to the host's
/// RESPONSE_DEADLINE.
pub(crate) fn connect(bus: &Bus, ids: &[Id]) -> Result<Client<NusbPipe>> {
    let mut c = Client::connect(bus.open()?)?;
    match bus.baud.as_str() {
        "auto" => match c.find_bus_baud()? {
            Some(rate) => eprintln!("bus at {} baud", rate.as_hz()),
            None => bail!("no servo bus found at any supported baud"),
        },
        s => c.bus_baud(crate::parse_rate(s)?)?,
    }
    for (id, held) in c.sync_response_deadline(ids, bus.deadline)? {
        eprintln!(
            "id {}: response_deadline_us {held} -> {} (volatile until SAVE)",
            id.as_byte(),
            bus.deadline
        );
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::Adapter;
    use crate::Cli;

    fn parse(argv: &[&str]) -> Cli {
        Cli::try_parse_from(argv).expect("parses")
    }

    #[test]
    fn the_adapter_option_names_the_adapter_every_verb_opens() {
        let cli = parse(&["osc-bus", "info"]);
        assert_eq!(cli.bus.adapter(), Adapter::First, "first by default");
        let cli = parse(&["osc-bus", "--adapter", "A1B2", "info"]);
        assert_eq!(cli.bus.adapter(), Adapter::Serial("A1B2"));
        let cli = parse(&[
            "osc-bus",
            "boot",
            "list",
            "--rate",
            "500000",
            "--adapter",
            "C3",
        ]);
        assert_eq!(
            cli.bus.adapter(),
            Adapter::Serial("C3"),
            "global: it also follows the verb"
        );
        let cli = parse(&["osc-bus", "--adapter=D4", "bootloader"]);
        assert_eq!(cli.bus.adapter(), Adapter::Serial("D4"));
    }
}
