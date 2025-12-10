# Override System Examples

This document demonstrates how the override system works with different scenarios.

## Scenario 1: Refreshing a Host IP

### SSH Config
```ssh-config
Host production-server
    HostName prod-server.example.com
    User deploy
    Port 22
    IdentityFile ~/.ssh/prod_key
    ForwardAgent yes
    ServerAliveInterval 60
    #ssh-selector_hostrefreshcommand aws ec2 describe-instances --instance-ids i-12345 --query 'Reservations[0].Instances[0].PublicIpAddress' --output text
```

### After Pressing 'r' (Refresh)
**New IP returned:** `54.123.45.67`

**Generated SSH Command:**
```bash
ssh -o HostName=54.123.45.67 production-server
```

**What happens:**
- The `-o HostName=54.123.45.67` overrides only the hostname
- SSH still reads `production-server` from config, getting:
  - User: deploy
  - Port: 22
  - IdentityFile: ~/.ssh/prod_key
  - ForwardAgent: yes
  - ServerAliveInterval: 60
- All other SSH config options remain active!

## Scenario 2: Editing Multiple Fields

### SSH Config
```ssh-config
Host dev-machine
    HostName dev.internal.com
    User developer
    Port 22
    IdentityFile ~/.ssh/dev_key
```

### After Editing in UI
- Changed **User** from "developer" to "admin"
- Changed **Port** from "22" to "2222"
- Left everything else unchanged

**Generated SSH Command:**
```bash
ssh -o User=admin -o Port=2222 dev-machine
```

**What happens:**
- Only overrides the User and Port
- HostName and IdentityFile are still read from the SSH config
- If the config has other options (like Compression, TCPKeepAlive), they're still active

## Scenario 3: Combining Refresh + Manual Edits

### SSH Config
```ssh-config
Host dynamic-host
    HostName old-ip.example.com
    User ubuntu
    Port 22
    IdentityFile ~/.ssh/default_key
    ProxyJump bastion-host
    #ssh-selector_hostrefreshcommand ssh bastion-host get-current-ip dynamic-host
```

### Steps
1. Press 'r' to refresh → New IP: `192.168.1.100`
2. Press 'e' to edit → Change User to "admin"

**Generated SSH Command:**
```bash
ssh -o HostName=192.168.1.100 -o User=admin dynamic-host
```

**What happens:**
- Overrides both the HostName (from refresh) and User (from edit)
- ProxyJump, Port, and IdentityFile still come from SSH config

## Scenario 4: Manual Host (Not from SSH Config)

### Manual Host Created in App
```
Name: Local VM
User: testuser
Host: 192.168.1.50
Port: 2222
Identity File: ~/.ssh/vm_key
```

**Generated SSH Command:**
```bash
ssh -p 2222 -i ~/.ssh/vm_key testuser@192.168.1.50
```

**What happens:**
- No config file to reference
- All options are explicitly specified in the command
- Traditional SSH command format (not using `-o` flags)

## Scenario 5: No Changes Made

### SSH Config
```ssh-config
Host staging-server
    HostName staging.example.com
    User deploy
```

### Viewing or Copying Without Changes

**Generated SSH Command:**
```bash
ssh staging-server
```

**What happens:**
- No overrides tracked
- Simple command using just the host alias
- SSH reads all options from config file

## Benefits of the Override System

1. **Selective Updates**: Only override what you change
2. **Config Preservation**: Unmapped SSH options (TCPKeepAlive, Compression, etc.) still work
3. **Future-Proof**: When save-to-config is implemented, we know exactly what changed
4. **Transparent**: The generated SSH command is exactly what you need
5. **Flexible**: Works with both SSH config hosts and manual hosts

## Technical: How Overrides are Tracked

The `HostOverrides` struct tracks modifications:

```rust
pub struct HostOverrides {
    pub user: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub identity_file: Option<String>,
    pub proxy_command: Option<String>,
    pub proxy_jump: Option<String>,
}
```

- If a field in `overrides` is `None`: Use SSH config value
- If a field in `overrides` is `Some(value)`: Override with `value` using `-o` flag
- The comparison happens against the original loaded values to detect changes
