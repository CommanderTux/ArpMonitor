using System.Net.NetworkInformation;
using PacketDotNet;
using SharpPcap;
using SharpPcap.LibPcap;

namespace ArpMonitor.Capture;

/// <summary>
/// Lightweight wrapper around SharpPcap. Handles interface enumeration
/// (Ethernet only), opening in promiscuous mode with an ARP BPF filter,
/// and parsing each captured frame into a <see cref="ArpEventArgs"/>.
/// </summary>
public sealed class ArpSniffer : IDisposable
{
    private ICaptureDevice? _device;
    private bool _disposed;

    public event EventHandler<ArpEventArgs>? ArpPacketReceived;

    public bool IsRunning => _device is { Started: true };

    /// <summary>
    /// Returns Ethernet-looking interfaces. Wi-Fi and loopback are filtered
    /// out by name because promiscuous mode on Wi-Fi is unreliable and
    /// loopback produces noise.
    /// </summary>
    public IReadOnlyList<InterfaceInfo> EnumerateEthernetInterfaces()
    {
        var devices = CaptureDeviceList.Instance;
        var results = new List<InterfaceInfo>();

        foreach (var dev in devices)
        {
            var name = dev.Name ?? string.Empty;
            var desc = dev.Description ?? string.Empty;

            // Skip anything that looks like loopback or wireless.
            if (ContainsAny(name, "loopback", "lo ") ||
                ContainsAny(desc, "loopback", "wi-fi", "wireless", "802.11", "wlan"))
            {
                continue;
            }

            results.Add(new InterfaceInfo(dev, $"{desc} ({dev.Name})"));
        }

        return results;
    }

    /// <summary>
    /// Opens the chosen device in promiscuous mode with a kernel-side ARP
    /// filter and starts background capture.
    /// </summary>
    public void Start(InterfaceInfo iface, bool promiscuous = true)
    {
        if (_device is not null)
            throw new InvalidOperationException("Capture already running. Call Stop first.");

        _device = iface.Device;
        _device.OnPacketArrival += OnPacketArrival;

        // 1000 ms read timeout lets StopCapture() return promptly.
        _device.Open(mode: promiscuous ? DeviceModes.Promiscuous : (DeviceModes)0, read_timeout: 1000);

        // Kernel-side BPF filter — only ARP frames reach the managed callback.
        _device.Filter = "arp";

        _device.StartCapture();
    }

    public void Stop()
    {
        if (_device is null) return;

        try
        {
            if (_device.Started)
                _device.StopCapture();
        }
        catch
        {
            // Driver may already be torn down — swallow on shutdown.
        }

        try
        {
            _device.Close();
        }
        catch
        {
            // Same — best effort.
        }

        _device.OnPacketArrival -= OnPacketArrival;
        _device = null;
    }

    private void OnPacketArrival(object sender, PacketCapture e)
    {
        try
        {
            // PacketCapture → RawCapture (SharpPcap) → parsed Packet (PacketDotNet).
            var rawCapture = e.GetPacket();
            var packet = rawCapture.GetPacket();

            if (packet.Extract<EthernetPacket>() is not { } eth)
                return;

            if (eth.PayloadPacket is not ArpPacket arp)
                return;

            var args = new ArpEventArgs
            {
                Timestamp = rawCapture.Timeval.Date,
                Operation = arp.Operation,
                SenderIp = arp.SenderProtocolAddress?.ToString() ?? "?",
                SenderMac = FormatMac(arp.SenderHardwareAddress),
                TargetIp = arp.TargetProtocolAddress?.ToString() ?? "?",
                TargetMac = FormatMac(arp.TargetHardwareAddress),
            };

            ArpPacketReceived?.Invoke(this, args);
        }
        catch
        {
            // A single malformed frame must not kill the capture loop.
        }
    }

    private static string FormatMac(PhysicalAddress? mac)
        => mac is null
            ? "?"
            : string.Join(':', mac.GetAddressBytes().Select(b => b.ToString("X2")));

    private static bool ContainsAny(string haystack, params string[] needles)
    {
        foreach (var n in needles)
            if (haystack.Contains(n, StringComparison.OrdinalIgnoreCase))
                return true;
        return false;
    }

    public void Dispose()
    {
        if (_disposed) return;
        _disposed = true;
        Stop();
    }
}

/// <summary>
/// Display-friendly view of a capture device, paired with the device itself
/// so the UI can hand the right one back to Start().
/// </summary>
public sealed record InterfaceInfo(ICaptureDevice Device, string DisplayName);
