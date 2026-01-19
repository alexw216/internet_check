use std::process::Command;
use std::time::Duration;
use std::thread;

fn is_internet_accessible() -> bool {
    Command::new("ping")
        .args(&["-c", "1", "-W", "2", "8.8.8.8"]) // Google DNS, 2s timeout
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn renew_dhcp(interface: &str) {
    println!("Renewing DHCP on {}", interface);
    let _ = Command::new("udhcpc")
        .args(&["-i", interface, "-n", "-q"])
        .status();
}

fn main() {
    let interface = "eth0";

    if is_internet_accessible() {
        println!("✅ Internet is accessible.");
    } else {
        println!("⚠️ Internet not accessible. Retrying DHCP...");
        renew_dhcp(interface);

        thread::sleep(Duration::from_secs(5)); // Wait before rechecking

        if is_internet_accessible() {
            println!("✅ Internet restored after DHCP renew.");
        } else {
            println!("❌ Internet still not accessible.");
        }
    }
}

