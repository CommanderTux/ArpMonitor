using System.IO;
using ArpMonitor.Capture;
using PacketDotNet;

namespace ArpMonitor.Logging;

/// <summary>
/// Append-only logger for ARP events. One file per day, one line per packet.
/// Thread-safe: a single lock guards both the current file handle and the
/// roll-over check, so two packets arriving on different threads can never
/// interleave mid-line.
/// </summary>
public sealed class ArpLogger : IDisposable
{
    private readonly string _directory;
    private readonly long _maxFileBytes;
    private readonly object _lock = new();
    private StreamWriter? _writer;
    private string? _currentFile;
    private DateTime _currentDay;

    public ArpLogger(string directory, int maxFileSizeMb = 50)
    {
        _directory = directory;
        _maxFileBytes = Math.Max(1, maxFileSizeMb) * 1024L * 1024L;
        Directory.CreateDirectory(_directory);
    }

    /// <summary>
    /// Append a single ARP event. <paramref name="alertText"/> may be empty
    /// for routine (non-suspicious) packets.
    /// </summary>
    public void Log(ArpEventArgs e, string alertText)
    {
        var line = FormatLine(e, alertText);
        lock (_lock)
        {
            EnsureWriter(e.Timestamp.Date);
            if (_writer!.BaseStream.Length > 0 && _writer.BaseStream.Length + System.Text.Encoding.UTF8.GetByteCount(line) + Environment.NewLine.Length > _maxFileBytes)
                OpenNextSegment(e.Timestamp.Date);
            _writer!.WriteLine(line);
            _writer.Flush();
        }
    }

    private void EnsureWriter(DateTime day)
    {
        if (_writer is not null && day == _currentDay && _currentFile is not null)
            return;

        _writer?.Dispose();
        _currentDay = day;
        OpenNextSegment(day, appendToAvailable: true);
    }

    private void OpenNextSegment(DateTime day, bool appendToAvailable = false)
    {
        _writer?.Dispose();
        var basePath = Path.Combine(_directory, $"log-{day:yyyyMMdd}");
        var segment = 1;
        string path;
        do
        {
            path = segment == 1 ? $"{basePath}.txt" : $"{basePath}-{segment}.txt";
            segment++;
        }
        while (File.Exists(path) && (!appendToAvailable || new FileInfo(path).Length >= _maxFileBytes));

        _currentFile = path;
        var stream = new FileStream(path, FileMode.Append, FileAccess.Write, FileShare.Read);
        _writer = new StreamWriter(stream) { AutoFlush = false };
    }

    private static string FormatLine(ArpEventArgs e, string alertText)
    {
        var op = e.Operation switch
        {
            ArpOperation.Request => "REQ",
            ArpOperation.Response => "RSP",
            _ => "?? "
        };

        var alertSuffix = string.IsNullOrEmpty(alertText) ? string.Empty : $" | {alertText}";
        return $"{e.Timestamp:yyyy-MM-dd HH:mm:ss.fff} {op} " +
               $"{e.SenderIp} ({e.SenderMac}) -> {e.TargetIp} ({e.TargetMac})" +
               alertSuffix;
    }

    public void Dispose()
    {
        lock (_lock)
        {
            _writer?.Dispose();
            _writer = null;
        }
    }
}
