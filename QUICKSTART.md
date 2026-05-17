# Quick Start Guide - Setup Arch RS

Get started with the Rust Arch Linux installer in 5 minutes.

## 1. Build the Project

```bash
cd setup_arch_rs
cargo build --release
```

The binary will be at `target/release/setup_arch` (~4MB).

## 2. Create Configuration

Copy and modify the example configuration:

```bash
cp examples/config.example.json5 my-config.json5
nano my-config.json5
```

**Minimal required fields:**
```json5
{
  partitions: {
    "/dev/sda": [
      {
        mount_point: "/",
        type: "linux filesystem",
        size: "100%",
        filesystem: "ext4"
      }
    ]
  },
  username: "myuser"
}
```

## 3. Run the Installer

```bash
sudo ./target/release/setup_arch -c my-config.json5 -b uefi
```

You'll be prompted for passwords if not in the config.

## 4. Configuration Examples

### Minimal Installation
```json5
{
  partitions: {
    "/dev/sda": [
      {
        mount_point: "/",
        type: "linux filesystem",
        size: "100%",
        filesystem: "ext4"
      }
    ]
  },
  username: "archuser"
}
```

### Full UEFI Installation with Multiple Partitions
```json5
{
  boot_mode: "uefi",
  partitions: {
    "/dev/sda": [
      {
        mount_point: "/boot",
        type: "XBOOTLDR",
        size: "1G",
        filesystem: "fat32"
      },
      {
        mount_point: "/efi",
        type: "uefi",
        size: "4G",
        filesystem: "fat32"
      },
      {
        mount_point: "swap",
        type: "linux swap",
        size: "8G"
      },
      {
        mount_point: "/",
        type: "linux filesystem",
        size: "20G",
        filesystem: "ext4"
      },
      {
        mount_point: "/home",
        type: "linux filesystem",
        size: "100%",
        filesystem: "ext4"
      }
    ]
  },
  username: "archuser",
  hostname: "mycomputer",
  locale: "en_US.UTF-8",
  root_password: "secureroot",
  user_password: "secureuser",
  mirror: "https://mirror.archlinux.org/arch",
  packages: ["vim", "git", "openssh", "neovim"]
}
```

### BIOS Installation
```json5
{
  boot_mode: "bios",
  partitions: {
    "/dev/sda": [
      {
        mount_point: "swap",
        type: "linux swap",
        size: "8G"
      },
      {
        mount_point: "/",
        type: "linux filesystem",
        size: "100%",
        filesystem: "ext4"
      }
    ]
  },
  username: "archuser"
}
```

### Multiple Devices
```json5
{
  boot_mode: "uefi",
  partitions: {
    "/dev/sda": [
      {
        mount_point: "/boot",
        type: "XBOOTLDR",
        size: "1G",
        filesystem: "fat32"
      },
      {
        mount_point: "/",
        type: "linux filesystem",
        size: "100%",
        filesystem: "ext4"
      }
    ],
    "/dev/sdb": [
      {
        mount_point: "/home",
        type: "linux filesystem",
        size: "100%",
        filesystem: "ext4"
      }
    ]
  },
  username: "archuser"
}
```

## 5. Command-line Options

### With Passwords as CLI Arguments
```bash
sudo ./target/release/setup_arch \
  -c config.json5 \
  -b uefi \
  -r "rootpass" \
  -u "userpass"
```

### Test Mode (Dry Run)
```bash
# Test mode doesn't require root and shows what commands would be executed
./target/release/setup_arch -c config.json5 -b uefi --test
```

### Override Boot Mode
```bash
# Use BIOS even if config specifies UEFI
sudo ./target/release/setup_arch -c config.json5 -b bios
```

## 6. Supported Filesystems

The `filesystem` field supports:
- `fat32` - FAT32 (for EFI/boot partitions)
- `ext4` - Ext4 (recommended for root/home)
- `btrfs` - Btrfs
- `xfs` - XFS
- `f2fs` - F2FS
- `ntfs` - NTFS
- `exfat` - exFAT
- Omit or empty string for Linux swap

## 7. What Gets Installed

The installer will:
- ✅ Partition disk according to configuration
- ✅ Format partitions with specified filesystems
- ✅ Install base Arch Linux system
- ✅ Configure locale and timezone
- ✅ Create user account (with wheel group)
- ✅ Install bootloader (GRUB for BIOS, systemd-boot or GRUB for UEFI)
- ✅ Mount partitions at configured mount points
- ✅ Install any additional packages specified

## 8. Device Path Examples

```bash
# SATA/SAS drives
"/dev/sda"              # First SATA drive
"/dev/sdb"              # Second SATA drive

# NVMe drives
"/dev/nvme0n1"          # First NVMe drive
"/dev/nvme1n1"          # Second NVMe drive

# Virtual machines
"/dev/vda"              # KVM/QEMU
"/dev/xvda"             # Xen
```

## 9. Validation

Configurations are validated against:
- Device path format (must match `/dev/(sd|nvme|vd)[a-z0-9]+`)
- Username length (3-32 characters)
- Hostname length (3-63 characters)
- Locale format (e.g., `en_US.UTF-8`)
- Required partitions for each device
- Filesystem support

## 10. Troubleshooting

### Test your configuration first
```bash
./target/release/setup_arch -c config.json5 -b uefi --test
```

### Check configuration validity
The validator will report:
- Schema violations
- Invalid device paths
- Unsupported filesystems
- Invalid locale formats

### Security Considerations
- Don't commit passwords to version control
- Use `-r` and `-u` flags for production installs
- Verify config.json5 before running installer
- Always test with `--test` flag first

# Locale examples
"en_US.UTF-8"          # Valid with UTF-8
"de_DE.UTF-8"          # Valid (German)
"en_US"                 # Valid (without .UTF-8)
```

### Invalid Configurations & Fixes

| Error | Fix |
|-------|-----|
| Device: `"sda"` | Use full path: `"/dev/sda"` |
| Username: `""` (empty) | Provide 1-32 char username |
| Hostname: `"this-is-a-very-long-hostname-that-exceeds-63-characters"` | Shorten to ≤63 chars |
| Locale: `"en-US"` | Use underscore: `"en_US.UTF-8"` |
| Package: `123` (number) | Use string: `"vim"` |

## 7. Testing Your Configuration

Before running the installer, test if your config is valid:

```bash
# The installer will validate before making changes
sudo ./target/release/setup_arch --config my-config.json
```

If the configuration is invalid, you'll see a clear error message like:
```
Configuration error: Invalid device format: 'sda' does not match pattern '^/dev/(sd|nvme|vd)[a-z0-9]+$'
```

## 8. Troubleshooting

### Error: "This script must be run as root"
**Solution:** Use `sudo`
```bash
sudo ./target/release/setup_arch --config config.json
```

### Error: "Configuration file not found"
**Solution:** Check the file path
```bash
ls -la config.json
# Use absolute path if needed
sudo ./target/release/setup_arch --config /full/path/to/config.json
```

### Error: "Invalid JSON in config file"
**Solution:** Check JSON syntax
```bash
cat config.json | jq .
# jq will show JSON parsing errors
```

### Error: "Configuration validation error"
**Solution:** Check the error message and fix the field
```bash
# Example error
"username must be between 1 and 32 characters"
# Fix: Edit config and ensure username is 1-32 chars
```

## 9. Common Use Cases

### USB/Laptop Installation
```json
{
  "device": "/dev/sda",
  "username": "myuser",
  "hostname": "laptop",
  "packages": ["gnome", "firefox", "git"]
}
```

### Server Installation
```json
{
  "device": "/dev/sda",
  "username": "admin",
  "hostname": "server01",
  "packages": ["openssh", "vim", "htop", "git", "curl"]
}
```

### Development Machine
```json
{
  "device": "/dev/nvme0n1",
  "username": "dev",
  "hostname": "dev-machine",
  "packages": ["vim", "git", "rustup", "cmake", "base-devel"]
}
```

## 10. Next Steps After Installation

After the installer completes:

1. Reboot the system
2. Remove installation media
3. Log in with the created user
4. Update system: `sudo pacman -Syu`
5. Install your preferred desktop environment or continue with CLI

## Tips & Best Practices

✅ **Do:**
- Use descriptive hostnames
- Install `openssh` for remote access
- Test config on non-production system first
- Keep backups before running installer
- Use strong passwords

❌ **Don't:**
- Specify wrong device (can destroy data!)
- Use special characters in username
- Run without sudo
- Modify config after starting installation

## Need Help?

Check these files for more information:
- [README.md](README.md) - Full documentation
- [IMPLEMENTATION.md](IMPLEMENTATION.md) - Technical details
- [config.example.json](config.example.json) - Complete example
- [config.invalid.examples.json](config.invalid.examples.json) - What not to do
