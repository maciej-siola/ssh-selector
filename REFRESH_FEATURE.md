# Host Refresh Feature

## Overview
The application now supports refreshing the hostname/IP address of SSH hosts in-memory by executing a configured command when the "r" button is pressed.

## Configuration

To enable the refresh feature for a host in your SSH config, add a special comment directive:

```ssh-config
Host myserver
    HostName old-ip-or-hostname
    User myuser
    Port 22
    #ssh-selector_hostrefreshcommand ssh some-bastion-host get-ip myserver
```

The `#ssh-selector_hostrefreshcommand` directive should be followed by the command to execute. This command should output the new IP address or hostname to stdout.

## Usage

1. Navigate to a host in the TUI that has a refresh command configured
2. Press `r` or `R` to refresh the host's IP/hostname
3. The command will be executed and the host's address will be updated in-memory
4. The updated address will be used for subsequent connections
5. The change is only in-memory and does not modify your SSH config file

## Command Examples

### Simple command
```ssh-config
#ssh-selector_hostrefreshcommand echo 192.168.1.100
```

### SSH-based command
Execute a command on a remote host to get an IP:
```ssh-config
#ssh-selector_hostrefreshcommand ssh bastion-host get-dynamic-ip server1
```

### Script-based command
```ssh-config
#ssh-selector_hostrefreshcommand /usr/local/bin/get-server-ip.sh myserver
```

### AWS CLI example
```ssh-config
#ssh-selector_hostrefreshcommand aws ec2 describe-instances --instance-ids i-1234567890abcdef0 --query 'Reservations[0].Instances[0].PublicIpAddress' --output text
```

## Command Requirements

The refresh command must:
- Output the new IP address or hostname to stdout
- Exit with status code 0 on success
- Return a non-empty result
- Complete in a reasonable time (the UI will be blocked during execution)

## Error Handling

If the refresh command:
- Is not configured for the host: Nothing happens when pressing 'r'
- Fails to execute: The error is silently ignored and the host address remains unchanged
- Returns an empty result: The host address remains unchanged

## Status Bar

The status bar now includes the `r: Refresh IP` option to indicate the feature is available.

## Implementation Details

### Override Mechanism

The application uses a smart override system:

- When you refresh a host or edit its settings, only the **changed fields** are tracked as overrides
- For SSH config hosts with overrides:
  - The SSH command uses `-o` flags to override only the changed values
  - Unchanged values continue to be read from your SSH config file
  - Example: If you only refresh the IP, the command becomes: `ssh -o HostName=new-ip myserver`
  - This ensures other SSH config options (like ForwardAgent, ServerAliveInterval, etc.) still work

- For manual hosts (not from SSH config):
  - All options are explicitly specified in the SSH command

### Technical Details

- The refresh happens in-memory only
- The original SSH config file is never modified
- The refresh can be performed multiple times
- Each refresh executes the configured command
- The feature works for both hosts at the root level and within folders
- Edit mode also uses the override system - only changed fields affect the SSH command

### Future: Saving to Config

The override system is designed to support future functionality:
- Saving modified hosts back to SSH config files
- The tracked overrides will indicate which fields need to be written
- Non-overridden fields will remain unchanged in the config file
