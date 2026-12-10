using PacketDotNet;

namespace ArpMonitor.Capture;

/// <summary>
/// Carries a single parsed ARP packet up from the capture thread to consumers
/// (the table store and the logger). Marshalling to the UI thread is the
/// receiver's responsibility.
/// </summary>
public sealed class ArpEventArgs : EventArgs
{
    public required DateTime Timestamp { get; init; }
    public required ArpOperation Operation { get; init; }
    public required string SenderIp { get; init; }
    public required string SenderMac { get; init; }
    public required string TargetIp { get; init; }
    public required string TargetMac { get; init; }
}