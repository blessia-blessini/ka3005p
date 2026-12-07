// The program behind both commands, ka3005p and psuctl (src/bin/main.rs,
// src/bin/psuctl.rs). `name` is what --help and --version show.
use anyhow::Context;
use clap::{CommandFactory, FromArgMatches};
use std::convert::TryInto;
use std::io::BufRead;
use std::process::exit;

//**************************************************************
// run
//**************************************************************
pub fn run(name: &'static str) -> ::anyhow::Result<(), anyhow::Error> {
    human_panic::setup_panic!();
    env_logger::init();
    let args = parse_from(name, std::env::args_os())?;

    if let ka3005p::cli::Command::List { verbose } = args.command {
        let devices = if verbose {
            // Verbose. List everything
            serialport::available_ports()?
        } else {
            // Just print devices and then exit
            ka3005p::list_serial_ports()
        };

        println!("{:#?}", devices);
        exit(0);
    }

    let mut serial = if let Some(device) = args.device {
        // User specified a device. Use that
        ka3005p::Ka3005p::new(&device)?
    } else {
        // Otherwise find the device automatically
        ka3005p::find_serial_port()?
    };

    match args.command {
        ka3005p::cli::Command::Status => {
            println!("{}", serial.status()?);
        }
        ka3005p::cli::Command::Interactive => {
            for line in std::io::BufReader::new(std::io::stdin()).lines() {
                let normalized = String::from(line?.trim());
                let mut argv: Vec<&str> = normalized.split(' ').collect();
                argv.insert(0, name);
                let arguments = parse_from(name, argv)?;
                serial.execute(
                    arguments
                        .command
                        .try_into()
                        .with_context(|| "unsupported command conversion")?,
                )?;
            }
        }
        _ => {
            serial.execute(
                args.command
                    .try_into()
                    .with_context(|| "unsupported command conversion")?,
            )?;
        }
    };
    exit(0);
}
// run END ******************************************************

//**************************************************************
// parse_from
//**************************************************************
/// Parse the command line under the given command name; on a usage error,
/// --help or --version clap prints and exits (exit code 2 or 0), as before.
fn parse_from<I, T>(name: &'static str, argv: I) -> anyhow::Result<ka3005p::cli::Ka3005p>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let matches = ka3005p::cli::Ka3005p::command()
        .name(name)
        .get_matches_from(argv);
    Ok(ka3005p::cli::Ka3005p::from_arg_matches(&matches)?)
}
// parse_from END ***********************************************
