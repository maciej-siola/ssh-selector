# SSH Selector - New Features

## Overview

This document describes the enhanced features of the SSH Selector TUI application, focusing on the dynamic host refresh capability and intelligent override system.

## Feature 1: Dynamic Host IP/Hostname Refresh

### What It Does
Allows you to dynamically update the IP address or hostname of an SSH host by executing a command, without modifying your SSH config files.

### Use Cases
- **AWS EC2 instances** with changing IPs
- **Docker containers** with dynamic IPs
- **VMs** behind NAT with port forwarding
- **Jump hosts** that need to query the actual server location
- **Dynamic DNS** hosts

### How to Use

#### 1. Configure the Refresh Command
In your SSH config file, add a special comment directive:

```ssh-config
Host myserver
    HostName old-or-static-hostname.com
    User ubuntu
    Port 22
    IdentityFile ~/.ssh/mykey
    #ssh-selector_hostrefreshcommand <your-command-here>
```

#### 2. Run the Application
```bash
./ssh-selector
# or
cargo run
```

#### 3. Refresh the Host
- Navigate to the host (arrow keys or j/k)
- Press `r` to execute the refresh command
- The new IP/hostname is updated in-memory
- The display updates to show the new address

#### 4. Connect or Copy
- Press `Enter` to connect using the new IP
- Press `c` to copy the SSH command with the new IP

### Example Commands

**AWS EC2:**
```ssh-config
#ssh-selector_hostrefreshcommand aws ec2 describe-instances --instance-ids i-1234567890abcdef0 --query 'Reservations[0].Instances[0].PublicIpAddress' --output text
```

**SSH to Jump Host:**
```ssh-config
#ssh-selector_hostrefreshcommand ssh bastion-server get-ip-for production-db
```

**Custom Script:**
```ssh-config
#ssh-selector_hostrefreshcommand /usr/local/bin/get-docker-ip.sh web-container
```

**kubectl (Kubernetes):**
```ssh-config
#ssh-selector_hostrefreshcommand kubectl get service my-service -o jsonpath='{.status.loadBalancer.ingress[0].ip}'
```

## Feature 2: Intelligent Override System

### What It Does
Tracks **only the fields you've modified** (via refresh or edit), and generates SSH commands that override only those fields while preserving all other SSH config options.

### Why This Matters
Traditional approaches might:
- ❌ Ignore your SSH config entirely
- ❌ Override everything, breaking advanced SSH options
- ❌ Create overly complex commands

Our override system:
- ✅ Overrides only changed fields
- ✅ Preserves unmapped SSH config options (ForwardAgent, Compression, TCPKeepAlive, etc.)
- ✅ Generates minimal, clean SSH commands
- ✅ Prepares for future save-to-config functionality

### How It Works

#### Example 1: Refresh Only
**SSH Config:**
```ssh-config
Host production-server
    HostName prod.example.com
    User deploy
    Port 22
    IdentityFile ~/.ssh/prod_key
    ForwardAgent yes
    ServerAliveInterval 60
```

**Action:** Press `r`, new IP returned: `54.123.45.67`

**Generated Command:**
```bash
ssh -o HostName=54.123.45.67 production-server
```

**Result:**
- ✅ New IP is used
- ✅ User, Port, IdentityFile from config still work
- ✅ ForwardAgent and ServerAliveInterval still active!

#### Example 2: Edit Multiple Fields
**Action:** Press `e`, change User to "admin" and Port to "2222"

**Generated Command:**
```bash
ssh -o User=admin -o Port=2222 production-server
```

**Result:**
- ✅ Only User and Port overridden
- ✅ HostName, IdentityFile, and other options from config still work

#### Example 3: Combined Refresh + Edit
**Action:** Refresh IP, then edit User

**Generated Command:**
```bash
ssh -o HostName=54.123.45.67 -o User=admin production-server
```

**Result:**
- ✅ Both overrides applied
- ✅ All other config options preserved

## Feature 3: Edit Mode Enhancements

### What Changed
Edit mode now uses the override system, meaning:
- Only fields you actually change are marked as overrides
- Unchanged fields continue to use SSH config values
- The resulting SSH command is minimal and correct

### How to Use
1. Select a host
2. Press `e` to enter edit mode
3. Modify the fields you want to change
4. Press `Enter` to connect with changes (temporary)
5. Press `c` to copy the command with changes
6. Press `s` to save (future: will write to config)

## Keyboard Shortcuts

### Normal Mode
| Key | Action |
|-----|--------|
| `↑`/`k` | Move up |
| `↓`/`j` | Move down |
| `Enter` | Connect to host / Open folder |
| `e` | Edit host settings |
| `r` | Refresh host IP/hostname |
| `c` | Copy SSH command to clipboard |
| `d`/`Tab` | Toggle details panel |
| `h`/`F1` | Toggle help |
| `q`/`ESC` | Back / Quit |

### Edit Mode
| Key | Action |
|-----|--------|
| `↑`/`↓`/`Tab` | Navigate fields |
| `←`/`→` | Move cursor |
| `Backspace` | Delete character |
| `Enter` | Connect with changes (temporary) |
| `s` | Save to config (future) |
| `c` | Copy command with changes |
| `ESC` | Cancel and return |

## Technical Documentation

For more detailed technical information, see:
- **`REFRESH_FEATURE.md`** - Detailed refresh feature documentation
- **`OVERRIDE_EXAMPLES.md`** - Step-by-step override system examples
- **`ARCHITECTURE_CHANGES.md`** - Technical architecture details

## Benefits Summary

### For Users
- 🚀 Connect to hosts with dynamic IPs
- 🔄 Refresh IPs without leaving the TUI
- ✏️ Edit host settings temporarily
- 📋 Copy correct SSH commands
- 🔒 Preserve all SSH config options

### For Developers
- 🏗️ Clean, maintainable architecture
- 🧪 Easy to test override behavior
- 📝 Prepared for save-to-config feature
- 🔍 Transparent field-level tracking

## Future Enhancements

The override system sets the foundation for:
1. **Save to Config** - Write overridden values back to SSH config files
2. **Diff View** - Show what's been changed vs. original config
3. **Reset Overrides** - Clear modifications and revert to config
4. **Batch Refresh** - Refresh multiple hosts at once
5. **Auto-refresh** - Periodically refresh hosts in the background

## Troubleshooting

### Refresh Command Not Working
- Ensure the command is properly configured in SSH config
- Test the command manually in a terminal
- Check that the command outputs only the IP/hostname (no extra text)
- Verify the command exits with status 0 on success

### SSH Connection Uses Old IP
- Verify you pressed `r` to refresh
- Check the details panel to see the current IP
- If still issues, edit the host manually and set the IP

### Override Not Applied
- Check if the field actually changed from the original value
- Use the details panel to verify the current value
- Copy the command and inspect the generated `-o` flags

## Getting Help

Run with `--help` to see usage information:
```bash
./ssh-selector --help
```

Or press `h` or `F1` within the application to see the help screen.
