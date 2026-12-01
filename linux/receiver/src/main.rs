#![cfg_attr(not(unix), allow(dead_code))]
mod assets;
mod crypto;
mod media;
mod output;
mod protocol;
#[cfg(unix)]
mod runtime;
mod tuning;
#[cfg(unix)]
mod usb;

use clap::Parser;
use std::{fmt, path::PathBuf, str::FromStr};

#[derive(Clone, Debug, PartialEq, Eq)]
struct UsbPort {
    bus: u8,
    ports: Vec<u8>,
}

impl FromStr for UsbPort {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        const FORMAT: &str = "Use BUS-PORT[.PORT...] (for example 1-2.3)";
        let (bus, ports) = value
            .split_once('-')
            .ok_or_else(|| anyhow::anyhow!(FORMAT))?;
        let number = |part: &str| {
            part.parse::<u8>()
                .ok()
                .filter(|n| *n != 0 && n.to_string() == part)
                .ok_or_else(|| anyhow::anyhow!(FORMAT))
        };
        let bus = number(bus)?;
        let ports = ports
            .split('.')
            .map(number)
            .collect::<Result<Vec<_>, _>>()?;
        anyhow::ensure!(ports.len() <= 7, "{FORMAT}");
        Ok(Self { bus, ports })
    }
}

impl fmt::Display for UsbPort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (first, rest) = self.ports.split_first().ok_or(fmt::Error)?;
        write!(f, "{}-{first}", self.bus)?;
        for port in rest {
            write!(f, ".{port}")?;
        }
        Ok(())
    }
}

fn default_root() -> PathBuf {
    std::env::var_os("TORNE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
fn default_state() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".local/state")
        })
        .join("torne")
}
#[derive(Parser, Debug)]
#[command(
    version,
    about = "CECH-ZD1J receiver: UHF 13..52 -> 188-byte TS on stdout"
)]
pub struct Args {
    #[arg(long)]
    channel: u32,
    #[arg(long,default_value_os_t=default_root())]
    root: PathBuf,
    #[arg(long, default_value = "BCJB95006/USRDIR/mb86h47_aac_trc.bin")]
    operational_firmware: PathBuf,
    /// Version of the firmware and the two PlayStation modules
    #[arg(long, value_parser = ["v110", "v200-experimental"], default_value = "v110")]
    asset_profile: String,
    #[arg(long,default_value_os_t=default_state())]
    state_dir: PathBuf,
    /// USB bus and physical port path, e.g. 1-2.3
    #[arg(long)]
    usb_port: Option<UsbPort>,
    /// 0: receive until SIGTERM or closed stdout
    #[arg(long, default_value_t = 0.0)]
    seconds: f64,
    /// Override the saved USB API sequence (modulo 64)
    #[arg(long)]
    sequence: Option<u64>,
    #[arg(long,value_parser=["auto","libusb"],default_value="auto")]
    backend: String,
    #[arg(long)]
    stop_file: Option<PathBuf>,
    /// Refuse to start if the selected tuner has already loaded firmware
    #[arg(long, requires = "usb_port")]
    require_cold_start: bool,
    /// Validate local files and libusb without opening USB
    #[arg(long)]
    check: bool,
}
impl Args {
    fn receiver_state_dir(&self) -> PathBuf {
        match &self.usb_port {
            Some(port) => self.state_dir.join(format!("usb-{port}")),
            None => self.state_dir.clone(),
        }
    }

    fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (13..=52).contains(&self.channel) && self.seconds.is_finite() && self.seconds >= 0.0,
            "Choose channel 13..52 and a finite nonnegative duration"
        );
        Ok(())
    }
}
fn main() -> std::process::ExitCode {
    let args = Args::parse();
    let result = args.validate().and_then(|()| {
        #[cfg(unix)]
        {
            runtime::run(args)
        }
        #[cfg(not(unix))]
        {
            let _ = args;
            anyhow::bail!(
                "This receiver uses the Linux/libusb backend; use BonDriver_Torne on Windows"
            )
        }
    });
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("torne: {e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_cli() {
        for (channel, seconds) in [
            ("12", "0"),
            ("53", "0"),
            ("20", "NaN"),
            ("20", "inf"),
            ("20", "-1"),
        ] {
            let parsed = Args::try_parse_from([
                "torne-recv",
                "--channel",
                channel,
                &format!("--seconds={seconds}"),
            ]);
            assert!(parsed.map(|a| a.validate().is_err()).unwrap_or(true));
        }
        assert!(
            Args::try_parse_from(["torne-recv", "--channel", "20", "--check"])
                .unwrap()
                .validate()
                .is_ok()
        );
    }

    #[test]
    fn usb_ports_use_separate_state_directories() {
        let parse = |port: &str| {
            Args::try_parse_from([
                "torne-recv",
                "--channel",
                "20",
                "--state-dir",
                "state",
                "--usb-port",
                port,
            ])
        };
        let first = parse("1-2.3").unwrap();
        assert_eq!(first.usb_port.unwrap().to_string(), "1-2.3");
        assert_eq!(
            parse("1-2.3").unwrap().receiver_state_dir(),
            PathBuf::from("state").join("usb-1-2.3")
        );
        assert_ne!(
            parse("1-2").unwrap().receiver_state_dir(),
            parse("2-2").unwrap().receiver_state_dir()
        );
        for invalid in [
            "1",
            "1-",
            "0-1",
            "1-0",
            "1-01",
            "1-256",
            "1-2..3",
            "1-1.2.3.4.5.6.7.8",
        ] {
            assert!(parse(invalid).is_err(), "{invalid}");
        }
    }
}
