# Setup Arch RS

A Rust implementation of the Arch Linux automated installer.

## Building

```bash
cargo build --release
```

The binary will be located at `target/release/setup_arch`.

## Usage

```bash
sudo ./target/release/setup_arch --config-path config.json5 --boot-mode uefi
```

### Command-line Options

- `-c, --config-path <PATH>` (Required): Path to JSON5 configuration file
- `-b, --boot-mode <MODE>` (Optional): Boot mode - `bios` or `uefi` (overrides config if provided)
- `-r, --root-password <PASSWORD>` (Optional): Root password (prompted if not provided)
- `-u, --user-password <PASSWORD>` (Optional): User password (prompted if not provided)
- `-t, --test`: Run in test mode (dry run - no actual commands executed)

### Examples

**Basic installation:**
```bash
sudo ./target/release/setup_arch -c config.json5 -b uefi
```

**With passwords:**
```bash
sudo ./target/release/setup_arch -c config.json5 -b uefi \
    -r "rootpass" -u "userpass"
```

**Test mode (dry run):**
```bash
./target/release/setup_arch -c config.json5 -b uefi --test
```

## Configuration

The installer requires a JSON5 configuration file. See `examples/config.example.json5` for a complete example.

### Configuration Structure

```json5
{
  // Optional: Boot mode (bios or uefi) - can be overridden via CLI
  boot_mode: "uefi",
  
  // Required: Partition configuration mapping device paths to partition arrays
  partitions: {
    "/dev/sda": [
      {
        mount_point: "/boot",           // Mount point (e.g., "/", "/boot", "swap")
        type: "XBOOTLDR",               // Partition type label
        size: "1G",                     // Partition size
        filesystem: "fat32"             // Filesystem type (optional for swap)
      }
      // ... more partitions
    ]
  },
  
  // Required: System username (3-32 characters)
  username: "archuser",
  
  // Optional: System hostname (3-63 characters, default: "archlinux")
  hostname: "myarch",
  
  // Optional: Locale (format: xx_YY.UTF-8, default: "en_US.UTF-8")
  locale: "en_US.UTF-8",
  
  // Optional: Root password (8+ characters)
  root_password: "secureroot",
  
  // Optional: User password (4+ characters)
  user_password: "secureuser",
  
  // Optional: Pacman mirror URL
  mirror: "https://mirror.archlinux.org/arch",
  
  // Optional: Additional packages to install
  packages: ["vim", "git", "openssh"]
}
```

### Supported Filesystems

- `fat32` - FAT32 (EFI, boot partitions)
- `ext4` - Ext4 (default Linux filesystem)
- `btrfs` - Btrfs
- `xfs` - XFS
- `f2fs` - F2FS
- `ntfs` - NTFS
- `exfat` - exFAT
- Empty string or omitted - Treated as Linux swap

## Configuration Validation

The application automatically validates the JSON5 configuration against a schema. Validation includes:

1. **JSON5 Syntax**: Ensures the file is valid JSON5
2. **Schema Compliance**: Validates against defined rules
3. **Field Types**: Ensures correct data types
4. **Field Formats**: Validates device paths, locale format, etc.
5. **Field Constraints**: Validates min/max length and pattern matching

## Requirements

- Running on Arch Linux ISO
- Must be run as root (except in test mode)
- Internet connection for downloading packages

## Installation Steps

1. Boot from Arch Linux ISO
2. Prepare your configuration file (JSON5 format)
3. Build the project:
   ```bash
   cargo build --release
   ```
4. Run the installer:
   ```bash
   sudo ./target/release/setup_arch -c /path/to/config.json5 -b uefi
   ```

## Architecture

The project is organized into modules:

- **main.rs**: CLI argument parsing and orchestration
- **config.rs**: Configuration loading and validation
- **config/partition.rs**: Partition configuration structures
- **config/partition_config.rs**: Partition mapping
- **config/json_config.rs**: JSON5 parsing and validation
- **command.rs**: Shell command execution utilities
- **installer.rs**: Core installation logic

## Error Handling

The installer provides detailed error messages for:
- Configuration validation failures
- Command execution failures
- File I/O errors
- Permission errors
- Unsupported filesystem types

## Testing

Run in test mode to preview installation steps without executing commands:

```bash
./target/release/setup_arch -c config.json5 -b uefi --test
```

Run unit tests:

```bash
cargo test
```

## Security Notes

- Passwords should not be stored in configuration files in production
- Use CLI arguments or prompts for sensitive information
- Always verify configuration before running the installer
- Use `--root-password` and `--user-password` flags or enter them at prompts
- Ensure proper file permissions on configuration files
- Consider using environment variables for sensitive data

## Building for Deployment

For a production release:

```bash
cargo build --release
strip target/release/setup_arch
```

The final binary will be at `target/release/setup_arch`.
