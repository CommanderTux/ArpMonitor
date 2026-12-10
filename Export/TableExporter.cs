using System.IO;
using System.Text;
using ArpMonitor.Models;

namespace ArpMonitor.Export;

/// <summary>
/// Writes a snapshot of the ARP table to a plain-text file. Format:
///
///   ARP Monitor snapshot — 2026-06-27 14:23:01
///   Hosts: 12   Alerts: 1
///
///   IP Address      MAC                First Seen       Last Seen        Count  Alert         Detail
///   --------------- ------------------ ---------------- ---------------- ------ ------------- ----------------
///   192.168.1.1     AA:BB:CC:DD:EE:FF  14:18:33         14:22:51         47
///   192.168.1.20    AA:BB:CC:DD:EE:FF  14:19:01         14:22:49         12     IP conflict   also claimed by ...
///
/// </summary>
public static class TableExporter
{
    public static void Write(string path, IEnumerable<ArpRow> rows, int alertCount)
    {
        var sb = new StringBuilder();
        var now = DateTime.Now;
        var list = rows.ToList();

        sb.AppendLine($"ARP Monitor snapshot — {now:yyyy-MM-dd HH:mm:ss}");
        sb.AppendLine($"Hosts: {list.Count}   Alerts: {alertCount}");
        sb.AppendLine();

        // Header
        sb.AppendLine($"{"IP Address",-15} {"MAC",-18} {"First Seen",-16} {"Last Seen",-16} {"Count",6}  {"Alert",-13} {"Detail"}");
        sb.AppendLine(new string('-', 100));

        foreach (var row in list.OrderBy(r => r.IpAddress, StringComparer.Ordinal))
        {
            sb.AppendLine(
                $"{row.IpAddress,-15} " +
                $"{row.MacAddress,-18} " +
                $"{row.FirstSeen:HH:mm:ss,-16} " +
                $"{row.LastSeen:HH:mm:ss,-16} " +
                $"{row.PacketCount,6}  " +
                $"{(string.IsNullOrEmpty(row.Alert) ? "-" : row.Alert),-13} " +
                $"{(string.IsNullOrEmpty(row.AlertDetail) ? "" : row.AlertDetail)}");
        }

        File.WriteAllText(path, sb.ToString(), Encoding.UTF8);
    }
}