# Architecture Changes: Override-Based System

## Summary

The application now uses a sophisticated override system that tracks field-level modifications to SSH hosts, enabling intelligent SSH command generation and preparing for future config-save functionality.

## Key Components

### 1. `HostOverrides` Struct (`src/ssh.rs`)

```rust
#[derive(Clone, Debug, Default)]
pub struct HostOverrides {
    pub user: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub identity_file: Option<String>,
    pub proxy_command: Option<String>,
    pub proxy_jump: Option<String>,
}
```

- Tracks **only** the fields that have been modified
- `None` = field not modified, use SSH config value
- `Some(value)` = field modified, override with this value

### 2. Enhanced `SshHost` (`src/ssh.rs`)

Added `overrides: HostOverrides` field to track modifications.

### 3. Smart `ssh_args()` Method (`src/ssh.rs`)

Three modes of operation:

**Mode 1: SSH Config Host with Overrides**
```rust
ConfigSource::SshConfig if self.has_overrides() => {
    // Use -o flags for only the overridden fields
    // Still reference the host alias so SSH config is read
    // Example: ssh -o HostName=1.2.3.4 -o User=admin myhost
}
```

**Mode 2: SSH Config Host without Overrides**
```rust
ConfigSource::SshConfig => {
    // Simple command, let SSH config do everything
    // Example: ssh myhost
}
```

**Mode 3: Manual Host**
```rust
ConfigSource::Manual => {
    // Full explicit command with all options
    // Example: ssh -p 2222 -i ~/.ssh/key user@host
}
```

### 4. Override Detection in `EditableHost` (`src/app.rs`)

The `to_ssh_host()` method now:
1. Compares each field against the original value
2. Sets `overrides.field` only if the value changed
3. Preserves the original value for future comparisons

### 5. Refresh Command Integration (`src/app.rs`)

When refreshing a host:
```rust
host.host = new_address.to_string();
host.overrides.host = Some(new_address.to_string());
```

## Benefits

### 1. **Correctness**
- SSH commands only override what's actually changed
- Unmapped SSH config options (ForwardAgent, Compression, etc.) continue to work
- No interference with existing SSH config functionality

### 2. **Efficiency**
- Minimal command-line arguments
- Cleaner, more readable SSH commands
- Faster command execution

### 3. **Transparency**
- Clear indication of what's been modified
- Easy to inspect which fields have overrides
- Generated commands match user expectations

### 4. **Future-Ready**
- Override tracking prepares for save-to-config feature
- Know exactly which fields need to be written to config
- Can implement selective config updates

### 5. **User Experience**
- Refresh works correctly with SSH config hosts
- Edit mode only affects changed fields
- Config preservation for advanced SSH options

## Example Workflows

### Refresh Workflow
1. User presses 'r' on a host with `selector_host_refresh_command`
2. Command executes and returns new IP
3. `host.host` updated to new IP
4. `host.overrides.host` set to new IP
5. SSH command generated: `ssh -o HostName=<new-ip> <hostname>`
6. Connection uses new IP while preserving all SSH config options

### Edit Workflow
1. User presses 'e' to edit host settings
2. User modifies User from "ubuntu" to "admin"
3. User modifies Port from "22" to "2222"
4. User leaves other fields unchanged
5. On save/connect, `to_ssh_host()` detects only these two changes
6. `overrides.user = Some("admin")` and `overrides.port = Some(2222)`
7. SSH command: `ssh -o User=admin -o Port=2222 <hostname>`
8. Other options (IdentityFile, ProxyJump, etc.) from SSH config still active

### Combined Workflow
1. User refreshes host → HostName override added
2. User edits User field → User override added
3. Both overrides tracked independently
4. SSH command: `ssh -o HostName=<new-ip> -o User=<new-user> <hostname>`
5. All other SSH config options preserved

## Migration Path to Save-to-Config

When implementing save functionality:

```rust
pub fn save_overrides_to_config(&self, host: &SshHost) -> Result<(), Error> {
    // Open SSH config file
    // Find the Host block
    
    if let Some(user) = &host.overrides.user {
        // Update or add: User <value>
    }
    if let Some(hostname) = &host.overrides.host {
        // Update or add: HostName <value>
    }
    // ... for each override field
    
    // Write back to file
    // Clear overrides after successful save
}
```

## Testing Considerations

To test the override system:
1. Create hosts with various SSH config options
2. Refresh and verify only HostName is overridden
3. Edit fields and verify only changed fields are overridden
4. Combine refresh + edit and verify both overrides work
5. Copy commands and verify they're correct
6. Connect and verify connection works with overrides

## Code Locations

- `src/ssh.rs`: `HostOverrides` struct, `ssh_args()` method, `has_overrides()` method
- `src/app.rs`: `to_ssh_host()` override detection, `update_host_address()` override setting
- Documentation: `REFRESH_FEATURE.md`, `OVERRIDE_EXAMPLES.md`
