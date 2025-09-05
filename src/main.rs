use wakeonlan_rs::{cli::Args, WolSender};

fn main() {
    let args = Args::parse_args();

    if let Err(e) = run(args) {
        eprintln!("❌ Error: {}", e);
        std::process::exit(1);
    }
}

fn run(args: Args) -> wakeonlan_rs::Result<()> {
    let mac = args.parse_mac()?;
    let target = args.parse_target()?;

    if args.verbose {
        println!("📡 Preparing to send Wake-on-LAN packet...");
        println!("  MAC Address: {}", mac);
        println!("  Target IP:   {}", target.ip());
        println!("  Target Port: {}", target.port());
    }

    let sender = WolSender::new()?;
    sender.send_wol(&mac, &target)?;

    if args.verbose {
        println!("✅ Magic packet sent successfully!");
        println!("  Packet size: 102 bytes");
        println!("  Protocol: UDP");
    } else {
        println!(
            "✅ Magic packet sent to {} (MAC: {}) on port {}",
            target.ip(),
            mac,
            target.port()
        );
    }

    Ok(())
}