use std::{thread, time::Duration};
use sysinfo::{System, Disks, Components, CpuRefreshKind};
use nix::sys::statvfs::statvfs;
use discord_rpc_client::Client;
use discord_rpc_client::models::Activity;

fn main() {
    let mut rpc = Client::new(1464140181127827548);
    rpc.start();

    let mut sys = System::new_all();
    sys.refresh_all();

    loop {
        sys.refresh_cpu_specifics(CpuRefreshKind::everything());
        sys.refresh_memory();

        // Total RAM in GB
        let total_ram = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        let used_ram = (sys.total_memory() - sys.available_memory()) as f64 / 1024.0 / 1024.0 / 1024.0;

        // Total disk space (used/total in TB) using statvfs to match df output
        let disks = Disks::new_with_refreshed_list();
        let mut total_disk: u64 = 0;
        let mut used_disk: u64 = 0;
        for disk in disks.list() {
            let fs = disk.file_system().to_string_lossy().to_lowercase();
            if !matches!(fs.as_str(), "ext4" | "ext3" | "ext2" | "btrfs" | "xfs" | "vfat" | "ntfs" | "exfat" | "f2fs" | "zfs" | "fuseblk") {
                continue;
            }
            if let Ok(stat) = statvfs(disk.mount_point()) {
                let block = stat.block_size() as u64;
                total_disk += stat.blocks() * block;
                used_disk += (stat.blocks() - stat.blocks_free()) * block;
            }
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
