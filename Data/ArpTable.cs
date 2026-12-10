using System.Collections.Concurrent;
using System.Collections.ObjectModel;
using System.Windows.Threading;
using ArpMonitor.Capture;
using ArpMonitor.Models;

namespace ArpMonitor.Data;

/// <summary>
/// Thread-safe store of ARP observations, with spoof detection and a
/// sliding-window eviction policy. <see cref="Rows"/> is bound to the UI's
/// DataGrid, so all mutations to it happen on the UI thread via the
/// supplied <see cref="Dispatcher"/>.
///
/// The capture thread may call <see cref="Ingest"/> at any time. Each call
/// updates an in-memory state dictionary (lock-free) and queues a flush
/// ticket. A timer coalesces flushes every <see cref="UiRefreshMs"/>
/// milliseconds, so a burst of 1000 ARP packets results in at most a
/// handful of UI updates.
/// </summary>
public sealed class ArpTable : IDisposable
{
    private readonly TimeSpan _window;
    private readonly bool _includeLinkLocal;
    private readonly DispatcherTimer _flushTimer;
    private readonly DispatcherTimer _evictTimer;

    // Authoritative state — written by capture thread, read by flush/evict timers.
    private readonly ConcurrentDictionary<string, ArpRow> _byIp = new();

    // Pending new rows to be added to the bound ObservableCollection.
    private readonly ConcurrentQueue<ArpRow> _pendingAdds = new();

    public ObservableCollection<ArpRow> Rows { get; } = new();

    public TimeSpan UiRefreshMs { get; }

    public ArpTable(Dispatcher dispatcher, TimeSpan window, TimeSpan uiRefresh, bool includeLinkLocal = false)
    {
        _window = window;
        _includeLinkLocal = includeLinkLocal;
        UiRefreshMs = uiRefresh;

        _flushTimer = new DispatcherTimer(DispatcherPriority.Background, dispatcher)
        {
            Interval = uiRefresh,
        };
        _flushTimer.Tick += (_, _) => Flush();
        _flushTimer.Start();

        // Eviction runs less often than the flush — once every 30s is plenty.
        _evictTimer = new DispatcherTimer(DispatcherPriority.Background, dispatcher)
        {
            Interval = TimeSpan.FromSeconds(30),
        };
        _evictTimer.Tick += (_, _) => EvictStale();
        _evictTimer.Start();
    }

    /// <summary>
    /// Process one captured ARP packet. The capture thread can call this
    /// directly — all state mutation is lock-free, UI work is deferred.
    /// </summary>
    public void Ingest(ArpEventArgs e)
        => IngestWithAlert(e, out _);

    /// <summary>
    /// Same as <see cref="Ingest"/>, but also reports the alert text applied
    /// to the row (or empty for routine packets) so the caller can decide
    /// whether to log it specially or to count it.
    /// </summary>
    public bool IngestWithAlert(ArpEventArgs e, out string alertText)
    {
        alertText = string.Empty;

        // Only the sender side is interesting for "who claims this IP/MAC".
        // Gratuitous ARPs use sender==target, so this still catches them.
        if (e.SenderIp == "?" || e.SenderMac == "?")
            return false;

        // Drop probes, conflicts, and other noise where the sender hasn't
        // yet claimed a usable address. 0.0.0.0 is the classic "ARP probe"
        // pattern (RFC 5227) — interesting at the protocol level, but it
        // has no host behind it yet and would otherwise create a row that
        // immediately looks like an IP conflict.
        if (!IsUsableSenderIp(e.SenderIp, _includeLinkLocal))
            return false;

        var nowUtc = DateTime.UtcNow;
        var (alertApplied, detail) = ApplyRules(e.SenderIp, e.SenderMac, e.Timestamp, nowUtc);

        if (!string.IsNullOrEmpty(alertApplied))
            alertText = detail is null ? alertApplied : $"{alertApplied}: {detail}";

        return !string.IsNullOrEmpty(alertApplied);
    }

    private static bool IsUsableSenderIp(string ip, bool includeLinkLocal)
    {
        if (!System.Net.IPAddress.TryParse(ip, out var addr))
            return false;

        // Treat any address that isn't a routable unicast v4 address as
        // unusable for our purposes. That covers 0.0.0.0 (probes), the
        // 127.0.0.0/8 loopback range, and the 169.254.0.0/16 link-local
        // range (though link-local is technically legal on some nets,
        // APIPA traffic is mostly noise from Windows machines with no
        // DHCP — feel free to relax this if you want it included).
        if (System.Net.IPAddress.IsLoopback(addr)) return false;
        if (addr.Equals(System.Net.IPAddress.Any)) return false;

        if (addr.AddressFamily == System.Net.Sockets.AddressFamily.InterNetwork)
        {
            var bytes = addr.GetAddressBytes();
            // 169.254.0.0/16 — link-local (APIPA).
            if (!includeLinkLocal && bytes[0] == 169 && bytes[1] == 254) return false;
            // 0.x.x.x — already covered by IPAddress.Any, but be explicit.
            if (bytes[0] == 0) return false;
        }

        return true;
    }

    /// <summary>
    /// Apply the spoof-detection rules. Returns the alert label and detail
    /// that should be logged for this packet (empty if routine).
    /// </summary>
    private (string alert, string? detail) ApplyRules(string ip, string mac, DateTime packetTime, DateTime nowUtc)
    {
        // TryAdd path: this packet is the very first we've seen for this IP.
        var newRow = CreateNewRow(ip, mac, packetTime, nowUtc);
        if (_byIp.TryAdd(ip, newRow))
        {
            // Only enqueue the row for UI binding once we have
            // exclusive ownership of this IP — otherwise a concurrent
            // packet for the same IP would race us and we'd add two rows.
            _pendingAdds.Enqueue(newRow);
            CheckIpConflicts(ip, mac);
            return ("New", null);
        }

        // Existing-row path. If nothing is changing, bail out without
        // touching the row — that way the DataGrid doesn't re-render on
        // every routine ARP repeat, and the per-host "last seen" stays
        // frozen at the time of the last interesting event.
        var existing = _byIp[ip];
        var sameMac = string.Equals(existing.MacAddress, mac, StringComparison.OrdinalIgnoreCase);
        if (sameMac && !existing.HasAlert)
            return (string.Empty, null);

        // Even if the MAC is the same, an outstanding IP-conflict alert
        // means we should still walk the table in case the conflicting
        // peer has gone away. (Cheap; only runs when an alert is active.)
        var oldMac = sameMac ? null : UpdateExistingRow(existing, mac, packetTime, nowUtc);
        CheckIpConflicts(ip, mac);

        if (oldMac is null)
            return (string.Empty, null);

        return ("MAC changed", $"old: {oldMac}");
    }

    /// <summary>
    /// Walks the table and flags any row whose MAC is now claimed by
    /// <paramref name="mac"/> under a different IP.
    /// </summary>
    private void CheckIpConflicts(string ip, string mac)
    {
        foreach (var (otherIp, otherRow) in _byIp)
        {
            if (otherIp == ip) continue;
            if (!string.Equals(otherRow.MacAddress, mac, StringComparison.OrdinalIgnoreCase))
                continue;

            if (!otherRow.HasAlert || otherRow.Alert != "IP conflict")
            {
                otherRow.Alert = "IP conflict";
                otherRow.AlertDetail = $"also claimed by {ip}";
            }
        }
    }

    private ArpRow CreateNewRow(string ip, string mac, DateTime packetTime, DateTime nowUtc)
    {
        var row = new ArpRow
        {
            IpAddress = ip,
            MacAddress = mac,
            FirstSeen = packetTime,
            LastSeen = packetTime,
            LastSeenUtc = nowUtc,
            PacketCount = 1,
            Alert = "New",
            AlertDetail = string.Empty,
        };
        // Caller is responsible for only enqueueing if TryAdd succeeded —
        // see Flush(), which filters out orphans whose IP lost the race.
        return row;
    }

    /// <summary>
/// Apply a repeat packet to an existing row. Returns the old MAC if it
/// changed (null otherwise). Also clears the temporary "New" tag on the
/// first repeat packet from the same MAC.
/// </summary>
private string? UpdateExistingRow(ArpRow row, string mac, DateTime packetTime, DateTime nowUtc)
    {
        row.PacketCount++;
        row.LastSeen = packetTime;
        row.LastSeenUtc = nowUtc;

        string? oldMac = null;
        if (!string.Equals(row.MacAddress, mac, StringComparison.OrdinalIgnoreCase))
        {
            oldMac = row.MacAddress;
            row.MacAddress = mac;
            row.Alert = "MAC changed";
            row.AlertDetail = $"old: {oldMac}";
        }
        else if (row.Alert == "New")
        {
            // First repeat packet from the same MAC — promote from "new" to clean.
            row.Alert = string.Empty;
            row.AlertDetail = string.Empty;
        }

        return oldMac;
    }

    /// <summary>
    /// Coalesce all queued new rows and add them to <see cref="Rows"/>.
    /// Runs on the UI thread. Property changes on existing rows propagate
    /// via <see cref="Models.ArpRow"/>'s INotifyPropertyChanged, so they
    /// don't need to be flushed here.
    /// </summary>
    private void Flush()
    {
        while (_pendingAdds.TryDequeue(out var newRow))
        {
            // Defensive: only add rows that are still in the authoritative
            // dictionary. If a concurrent ingest lost the TryAdd race,
            // its row was never enqueued (see ApplyRules) — but if anything
            // ever does enqueue a stale row, drop it here rather than
            // creating a duplicate in the UI.
            if (!_byIp.TryGetValue(newRow.IpAddress, out var current) ||
                !ReferenceEquals(current, newRow))
            {
                continue;
            }
            Rows.Add(newRow);
        }
    }

    private void EvictStale()
    {
        var cutoff = DateTime.UtcNow - _window;
        var toRemove = new List<ArpRow>();

        foreach (var row in Rows)
        {
            if (row.LastSeenUtc < cutoff)
                toRemove.Add(row);
        }

        foreach (var row in toRemove)
        {
            _byIp.TryRemove(row.IpAddress, out _);
            Rows.Remove(row);
        }
    }

    /// <summary>
    /// Remove a single row by IP address. Safe to call from the UI thread;
    /// no-op if the IP isn't present.
    /// </summary>
    public void Remove(string ip)
    {
        if (_byIp.TryRemove(ip, out var row))
            Rows.Remove(row);
    }

    /// <summary>
    /// Returns a stable snapshot of the current rows. Safe to enumerate
    /// from any thread; the underlying collection may be mutated freely
    /// afterwards without affecting the snapshot.
    /// </summary>
    public IReadOnlyList<Models.ArpRow> Snapshot()
        => Rows.ToList();

    /// <summary>
    /// Empty the entire table. Typically invoked by the user via the
    /// Clear button or the context menu's "Clear all" item.
    /// </summary>
    public void Clear()
    {
        _byIp.Clear();
        // Also drop anything queued for add, otherwise a packet that
        // arrived just before Clear() would re-populate the table on
        // the next flush tick.
        while (_pendingAdds.TryDequeue(out _)) { }
        Rows.Clear();
    }

    public void Dispose()
    {
        _flushTimer.Stop();
        _evictTimer.Stop();
    }
}
