use crate::command::{assert_root, run_cmd};
use crate::config::Config;
use std::env;

mod error;
use anyhow::Error;
use error::InstallerError;

pub struct Installer {
    config: Config,
    test_mode: bool,
}

impl Installer {
    pub fn new(config: Config, test_mode: bool) -> Result<Self, InstallerError> {
        if !test_mode {
            assert_root()?;
        }

        Ok(Installer { config, test_mode })
    }

    fn run_cmd(&self, cmd_parts: &[&str], output_file: Option<&str>) -> Result<(), InstallerError> {
        run_cmd(cmd_parts, output_file, self.test_mode)
            .map_err(|err| InstallerError::CommandError(err))
    }

    pub fn install_packages(&self) -> Result<(), InstallerError> {
        let mut packages = vec!["base", "linux", "linux-firmware"];
        let config_packages: Vec<&str> = self
            .config
            .get_packages()
            .iter()
            .map(|s| s.as_str())
            .collect();
        packages.extend(config_packages);

        let mut cmd = vec!["pacstrap", "/mnt"];
        cmd.extend(&packages);

        if let Some(mirror) = &self.config.get_mirror() {
            unsafe {
                env::set_var("PACMAN_MIRROR", mirror);
            }
        }

        self.run_cmd(&cmd.iter().map(|s| s.as_ref()).collect::<Vec<_>>(), None)?;
        Ok(())
    }

    pub fn configure_system(
        &self,
        root_password: &str,
        user_password: &str,
    ) -> Result<(), InstallerError> {
        let locale_prefix = self
            .config
            .get_locale()
            .split('.')
            .next()
            .unwrap_or("en_US");

        self.arch_chroot(&format!(
            "ln -sf /usr/share/zoneinfo/{} /etc/localtime",
            locale_prefix
        ))?;
        self.arch_chroot("hwclock --systohc")?;
        self.arch_chroot(&format!(
            "echo '{} UTF-8' > /etc/locale.gen",
            self.config.get_locale()
        ))?;
        self.arch_chroot("locale-gen")?;
        self.arch_chroot(&format!(
            "echo LANG={} > /etc/locale.conf",
            self.config.get_locale()
        ))?;
        self.arch_chroot(&format!(
            "echo {} > /etc/hostname",
            self.config.get_hostname()
        ))?;
        self.arch_chroot("echo '127.0.0.1 localhost' > /etc/hosts")?;
        self.arch_chroot("echo '::1       localhost' >> /etc/hosts")?;
        self.arch_chroot(&format!(
            "echo '127.0.1.1 {}.localdomain {}' >> /etc/hosts",
            self.config.get_hostname(),
            self.config.get_hostname()
        ))?;
        self.arch_chroot("systemctl enable NetworkManager")?;
        self.arch_chroot(&format!(
            "useradd -m -G wheel -s /bin/bash {}",
            self.config.get_username()
        ))?;
        self.arch_chroot(&format!(
            "echo '{}:{}' | chpasswd",
            self.config.get_username(),
            user_password
        ))?;
        self.arch_chroot(&format!("echo 'root:{}' | chpasswd", root_password))?;
        self.arch_chroot("pacman -S --noconfirm grub efibootmgr")?;
        self.arch_chroot("mkdir -p /efi")?;
        self.arch_chroot(
            "grub-install --target=x86_64-efi --efi-directory=/efi --bootloader-id=GRUB",
        )?;
        self.arch_chroot("grub-mkconfig -o /boot/grub/grub.cfg")?;

        Ok(())
    }

    fn arch_chroot(&self, command: &str) -> Result<(), InstallerError> {
        self.run_cmd(
            &["arch-chroot", "/mnt", "/usr/bin/bash", "-c", command],
            None,
        )?;
        Ok(())
    }

    pub fn run(mut self) -> Result<(), Error> {
        if self.test_mode {
            println!("🧪 Running in TEST MODE (dry run - no actual commands will be executed)\n");
        }
        println!("Starting Arch Linux installation...");

        self.config.setup_partitions(self.test_mode);
        println!("✓ Disk partitioned");

        self.install_packages()?;
        println!("✓ Base system installed");

        self.configure_system(
            self.config.get_root_password(),
            self.config.get_user_password(),
        )?;
        println!("✓ System configured");

        println!("\n✓ Installation complete. Reboot and remove the installation media.");
        Ok(())
    }
}
