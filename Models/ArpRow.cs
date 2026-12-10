using System.ComponentModel;
using System.Runtime.CompilerServices;

namespace ArpMonitor.Models;

/// <summary>
/// One row in the live ARP table. Bound directly to the DataGrid, so all
/// properties raise PropertyChanged so the UI updates without recreating
/// the row.
/// </summary>
public sealed class ArpRow : INotifyPropertyChanged
{
    private string _alert = string.Empty;
    private string _alertDetail = string.Empty;
    private DateTime _firstSeen;
    private DateTime _lastSeen;
    private DateTime _lastSeenUtc; // normalized clock for eviction decisions
    private long _packetCount;
    private bool _hasAlert;

    public required string IpAddress { get; init; }
    public required string MacAddress { get; set; }

    public DateTime FirstSeen
    {
        get => _firstSeen;
        set { if (_firstSeen != value) { _firstSeen = value; OnChanged(); } }
    }

    public DateTime LastSeen
    {
        get => _lastSeen;
        set { if (_lastSeen != value) { _lastSeen = value; OnChanged(); } }
    }

    /// <summary>UTC clock value used for sliding-window eviction. Not displayed.</summary>
    public DateTime LastSeenUtc
    {
        get => _lastSeenUtc;
        set { if (_lastSeenUtc != value) { _lastSeenUtc = value; OnChanged(); } }
    }

    public long PacketCount
    {
        get => _packetCount;
        set { if (_packetCount != value) { _packetCount = value; OnChanged(); } }
    }

    /// <summary>Short tag such as "MAC changed", "IP conflict", "New".</summary>
    public string Alert
    {
        get => _alert;
        set
        {
            if (_alert != value)
            {
                _alert = value;
                HasAlert = !string.IsNullOrEmpty(value);
                OnChanged();
            }
        }
    }

    /// <summary>Extra context, e.g. the old MAC that was replaced.</summary>
    public string AlertDetail
    {
        get => _alertDetail;
        set { if (_alertDetail != value) { _alertDetail = value; OnChanged(); } }
    }

    public bool HasAlert
    {
        get => _hasAlert;
        private set { if (_hasAlert != value) { _hasAlert = value; OnChanged(); } }
    }

    public event PropertyChangedEventHandler? PropertyChanged;
    private void OnChanged([CallerMemberName] string? name = null)
        => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
}