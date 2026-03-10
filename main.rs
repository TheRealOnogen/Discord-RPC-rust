use std::{thread, time::Duration};
use sysinfo::{System, Disks, Components, CpuRefreshKind};
use discord_rpc_client::Client;
use discord_rpc_client::models::Activity;

fn main() {
    let mut rpc = Client::new(ur bot id here); 
    rpc.start();

    let mut sys = System::new_all();
    sys.refresh_all();

    loop {
        sys.refresh_cpu_specifics(CpuRefreshKind::everything());
        sys.refresh_memory();

        // Total RAM in GB
        let total_ram = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        let used_ram = sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;

        // Total disk space (used/total in TB)
        let disks = Disks::new_with_refreshed_list();
        let mut total_disk: u64 = 0;
        let mut used_disk: u64 = 0;
        for disk in disks.list() {
            total_disk += disk.total_space();
            used_disk += disk.total_space() - disk.available_space();
        }
        let total_disk_tb = total_disk as f64 / 1024.0 / 1024.0 / 1024.0 / 1024.0;
        let used_disk_tb = used_disk as f64 / 1024.0 / 1024.0 / 1024.0 / 1024.0;

        // CPU info
        let cpus = sys.cpus();
        let cpu_usage: f32 = cpus.iter().map(|cpu| cpu.cpu_usage()).sum::<f32>() / cpus.len() as f32;
        let cpu_freq_ghz = cpus.iter().map(|cpu| cpu.frequency() as f64).sum::<f64>() / cpus.len() as f64 / 1000.0;

        // CPU temperature
        let components = Components::new_with_refreshed_list();
        let cpu_temp = components
            .list()
            .iter()
            .find(|c| c.label().to_lowercase().contains("package id"))
            .and_then(|c| c.temperature());

        let cpu_temp_str = match cpu_temp {
            Some(t) => format!(" | {:.0}°C", t),
            None => " | N/A°C".to_string(),
        };

        // Update Discord
        if let Err(err) = rpc.set_activity(|act: Activity| {
            act.state(format!(
                "RAM {:.1}/{:.1}G | DRV {:.2}/{:.2}T",
                used_ram, total_ram, used_disk_tb, total_disk_tb
            ))
            .details(format!(
                "CPU {:.1}% @ {:.2} GHz{}",
                cpu_usage, cpu_freq_ghz, cpu_temp_str
            ))
        }) {
            eprintln!("Failed to update RPC: {:?}", err);
        }

        thread::sleep(Duration::from_secs(2));
    }
}
