using System.Collections.Concurrent;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Media;
using System.Text.Json;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Media;
using System.Windows.Threading;
using ArpMonitor.Capture;
using ArpMonitor.Data;
using ArpMonitor.Export;
using ArpMonitor.Logging;
using ArpMonitor.Models;

namespace ArpMonitor;

public partial class MainWindow : Window
{
    private readonly ArpSniffer _sniffer = new();
    private readonly ObservableCollection<MonitorEvent> _events = new();
    private readonly ObservableCollection<ArpLogEntry> _logEntries = new();
    private readonly ConcurrentDictionary<string, ConcurrentDictionary<string, byte>> _ipsByMac = new(StringComparer.OrdinalIgnoreCase);
    private readonly ConcurrentDictionary<string, DateTime> _lastActivityByIp = new(StringComparer.OrdinalIgnoreCase);
    private ICollectionView? _eventsView;
    private ICollectionView? _logView;
    private ICollectionView? _arpView;
    private ArpTable? _table;
    private ArpLogger? _logger;
    private AppSettings _settings = new();
    private IReadOnlyList<InterfaceInfo> _interfaces = Array.Empty<InterfaceInfo>();
    private InterfaceInfo? _selectedInterface;
    private string _activeLogDirectory = string.Empty;
    private bool _syncingInterfaceSelection;
    private long _totalArp;
    private long _alertCount;
    private string _lastAlertText = string.Empty;
    private DateTime _lastAlertAt;
    private readonly DispatcherTimer _countsTimer;

    public MainWindow()
    {
        InitializeComponent();

        _settings = LoadSettings();
        ApplySettingsToControls();
        _eventsView = CollectionViewSource.GetDefaultView(_events);
        _eventsView.Filter = EventMatches;
        EventsGrid.ItemsSource = _eventsView;
        _logView = CollectionViewSource.GetDefaultView(_logEntries);
        _logView.Filter = LogMatches;
        LogGrid.ItemsSource = _logView;

        _countsTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(500) };
        _countsTimer.Tick += (_, _) => RefreshCounts();
        _countsTimer.Start();

        LoadInterfaces();
        RefreshLogs();
        NavigateTo(EventsPage, "Events");

        Closed += (_, _) =>
        {
            _sniffer.ArpPacketReceived -= OnArpPacket;
            _sniffer.Stop();
            _sniffer.Dispose();
            _table?.Dispose();
            _logger?.Dispose();
        };
    }

    private void LoadInterfaces()
    {
        try
        {
            _interfaces = _sniffer.EnumerateEthernetInterfaces();
            _syncingInterfaceSelection = true;
            InterfaceCombo.ItemsSource = _interfaces;
            OptionsInterfaceList.ItemsSource = _interfaces;

            if (_interfaces.Count > 0)
            {
                var preferred = _interfaces.FirstOrDefault(i =>
                    (!string.IsNullOrWhiteSpace(_settings.InterfaceName) && i.Device.Name == _settings.InterfaceName) ||
                    i.DisplayName.Contains(_settings.AutoSelectInterfaceSubstring, StringComparison.OrdinalIgnoreCase));
                _selectedInterface = preferred ?? _interfaces[0];
                InterfaceCombo.SelectedItem = _selectedInterface;
                OptionsInterfaceList.SelectedItem = _selectedInterface;
            }
            else
            {
                SetStatus("No capture interfaces found. Is Npcap installed?", isRunning: false, error: true);
            }
        }
        catch (Exception ex)
        {
            SetStatus($"Failed to enumerate interfaces: {ex.Message}", isRunning: false, error: true);
        }
        finally
        {
            _syncingInterfaceSelection = false;
        }
    }

    private void InterfaceCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (InterfaceCombo.SelectedItem is not InterfaceInfo iface) return;
        _selectedInterface = iface;
        if (_syncingInterfaceSelection) return;

        _syncingInterfaceSelection = true;
        OptionsInterfaceList.SelectedItem = iface;
        _syncingInterfaceSelection = false;
    }

    private void OptionsInterfaceList_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_syncingInterfaceSelection || OptionsInterfaceList.SelectedItem is not InterfaceInfo iface) return;
        _syncingInterfaceSelection = true;
        InterfaceCombo.SelectedItem = iface;
        _selectedInterface = iface;
        _syncingInterfaceSelection = false;
    }

    private void StartButton_Click(object sender, RoutedEventArgs e)
    {
        if (InterfaceCombo.SelectedItem is not InterfaceInfo iface)
        {
            MessageBox.Show(this, "Pick a network adapter first.", "ArpMonitor",
                MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        try
        {
            _settings = ReadSettingsFromControls();
            SaveSettings(_settings);
            _selectedInterface = iface;

            _sniffer.ArpPacketReceived -= OnArpPacket;
            _table?.Dispose();
            _logger?.Dispose();
            _table = new ArpTable(
                Dispatcher,
                TimeSpan.FromMinutes(_settings.WindowMinutes),
                TimeSpan.FromMilliseconds(_settings.UiRefreshMs),
                _settings.IncludeLinkLocal);
            _arpView = CollectionViewSource.GetDefaultView(_table.Rows);
            _arpView.Filter = HostMatches;
            ArpGrid.ItemsSource = _arpView;

            _activeLogDirectory = Environment.ExpandEnvironmentVariables(_settings.LogDirectory);
            _logger = new ArpLogger(_activeLogDirectory, _settings.MaxLogSizeMb);
            LogPathText.Text = $"Log: {_activeLogDirectory}";

            _totalArp = 0;
            _alertCount = 0;
            _lastActivityByIp.Clear();
            _ipsByMac.Clear();
            _sniffer.ArpPacketReceived += OnArpPacket;
            _sniffer.Start(iface, _settings.Promiscuous);

            StartButton.IsEnabled = false;
            StopButton.IsEnabled = true;
            ClearHostsButton.IsEnabled = true;
            InterfaceCombo.IsEnabled = false;
            OptionsInterfaceList.IsEnabled = false;
            SetStatus($"Capturing on {iface.DisplayName}", isRunning: true);
            RefreshLogs();
        }
        catch (Exception ex)
        {
            _sniffer.ArpPacketReceived -= OnArpPacket;
            _sniffer.Stop();
            _table?.Dispose();
            _table = null;
            _logger?.Dispose();
            _logger = null;
            StartButton.IsEnabled = true;
            StopButton.IsEnabled = false;
            ClearHostsButton.IsEnabled = false;
            InterfaceCombo.IsEnabled = true;
            OptionsInterfaceList.IsEnabled = true;
            SetStatus($"Failed to start: {ex.Message}", isRunning: false, error: true);
            MessageBox.Show(this,
                $"{ex.Message}\n\nCommon causes:\n  • Npcap is not installed (https://npcap.com).\n  • The app is not running as Administrator.",
                "ArpMonitor — start failed", MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }

    private void StopButton_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            _sniffer.ArpPacketReceived -= OnArpPacket;
            _sniffer.Stop();
        }
        finally
        {
            _logger?.Dispose();
            _logger = null;
            StartButton.IsEnabled = true;
            StopButton.IsEnabled = false;
            ClearHostsButton.IsEnabled = false;
            InterfaceCombo.IsEnabled = true;
            OptionsInterfaceList.IsEnabled = true;
            SetStatus("Stopped", isRunning: false);
            RefreshLogs();
        }
    }

    private void OnArpPacket(object? sender, ArpEventArgs e)
    {
        Interlocked.Increment(ref _totalArp);
        var table = _table;
        if (table is null) return;

        var alerted = table.IngestWithAlert(e, out var alertText);
        if (alerted) Interlocked.Increment(ref _alertCount);
        _logger?.Log(e, alertText);

        var eventType = string.Empty;
        if (alerted && alertText.StartsWith("New", StringComparison.OrdinalIgnoreCase))
            eventType = "New station";
        else if (alerted && alertText.StartsWith("MAC changed", StringComparison.OrdinalIgnoreCase))
            eventType = "Changed ethernet address";

        if (!string.IsNullOrEmpty(e.SenderMac) && e.SenderMac != "?" && e.SenderIp != "?")
        {
            var ips = _ipsByMac.GetOrAdd(e.SenderMac, _ => new ConcurrentDictionary<string, byte>(StringComparer.OrdinalIgnoreCase));
            if (ips.TryAdd(e.SenderIp, 0) && ips.Count > 1)
                QueueMonitorEvent("Ethernet mismatch", $"{e.SenderMac} is claiming multiple IP addresses: {string.Join(", ", ips.Keys.OrderBy(x => x, StringComparer.Ordinal))}", e.SenderIp, e.SenderMac, e.Timestamp);
        }

        if (eventType.Length > 0)
        {
            QueueMonitorEvent(eventType, $"{e.SenderIp} is using {e.SenderMac}" +
                (string.IsNullOrEmpty(alertText) || alertText == "New" ? string.Empty : $" — {alertText}"),
                e.SenderIp, e.SenderMac, e.Timestamp);
        }
        else if (_settings.TrackActivity && _settings.LogRoutineCheck && e.SenderIp != "?")
        {
            var now = DateTime.UtcNow;
            if (!_lastActivityByIp.TryGetValue(e.SenderIp, out var last) || now - last >= TimeSpan.FromSeconds(30))
            {
                _lastActivityByIp[e.SenderIp] = now;
                QueueMonitorEvent("New activity", $"ARP {e.Operation}: {e.SenderIp} ({e.SenderMac}) → {e.TargetIp}", e.SenderIp, e.SenderMac, e.Timestamp);
            }
        }

        if (alerted)
        {
            _lastAlertText = $"{alertText} — {e.SenderIp}";
            _lastAlertAt = DateTime.UtcNow;
            if (_settings.PlaySound)
                Dispatcher.BeginInvoke(new Action(() => SystemSounds.Exclamation.Play()));
        }
    }

    private void QueueMonitorEvent(string type, string details, string ip, string mac, DateTime timestamp)
    {
        if (type == "New activity" && !_settings.TrackActivity) return;
        if (type == "New station" && !_settings.TrackNewStation) return;
        if (type == "Changed ethernet address" && !_settings.TrackMacChange) return;
        if (type == "Ethernet mismatch" && !_settings.TrackMismatch) return;

        Dispatcher.BeginInvoke(new Action(() =>
        {
            _events.Insert(0, new MonitorEvent
            {
                Timestamp = timestamp,
                Type = type,
                Details = details,
                Ip = ip,
                Mac = mac,
            });
            while (_events.Count > 5000) _events.RemoveAt(_events.Count - 1);
        }));
    }

    private void RefreshCounts()
    {
        var table = _table;
        CountsText.Text = table is null
            ? "ARP: 0  |  Hosts: 0  |  Alerts: 0"
            : $"ARP: {Interlocked.Read(ref _totalArp)}  |  Hosts: {table.Rows.Count}  |  Alerts: {Interlocked.Read(ref _alertCount)}";
        HostCountText.Text = table is null ? "Known IP / MAC pairs" : $"Known IP / MAC pairs: {table.Rows.Count}";

        if (_sniffer.IsRunning)
        {
            var showAlert = _settings.ShowPopupBalloon && !string.IsNullOrEmpty(_lastAlertText) && DateTime.UtcNow - _lastAlertAt < TimeSpan.FromSeconds(5);
            SetStatus(showAlert ? $"Alert: {_lastAlertText}" : $"Capturing on {_selectedInterface?.DisplayName ?? "adapter"}", isRunning: true);
        }
    }

    private void SetStatus(string text, bool isRunning, bool error = false)
    {
        StatusText.Text = text;
        StatusDot.Fill = error ? Brushes.OrangeRed : (isRunning ? Brushes.LimeGreen : Brushes.Gray);
        StatusText.ToolTip = text;
    }

    private void NavigateEvents_Click(object sender, RoutedEventArgs e) => NavigateTo(EventsPage, "Events");
    private void NavigateLog_Click(object sender, RoutedEventArgs e) { NavigateTo(LogPage, "ARP Log"); RefreshLogs(); }
    private void NavigateHosts_Click(object sender, RoutedEventArgs e) => NavigateTo(HostsPage, "IP - MAC");
    private void NavigateOptions_Click(object sender, RoutedEventArgs e) => NavigateTo(OptionsPage, "Options");
    private void NavigateAbout_Click(object sender, RoutedEventArgs e) => NavigateTo(AboutPage, "About");

    private void NavigateTo(UIElement page, string title)
    {
        EventsPage.Visibility = Visibility.Collapsed;
        LogPage.Visibility = Visibility.Collapsed;
        HostsPage.Visibility = Visibility.Collapsed;
        OptionsPage.Visibility = Visibility.Collapsed;
        AboutPage.Visibility = Visibility.Collapsed;
        page.Visibility = Visibility.Visible;
        PageTitle.Text = title;

        EventsNavButton.Background = page == EventsPage ? new SolidColorBrush(Color.FromRgb(241, 245, 251)) : Brushes.Transparent;
        LogNavButton.Background = page == LogPage ? new SolidColorBrush(Color.FromRgb(241, 245, 251)) : Brushes.Transparent;
        HostsNavButton.Background = page == HostsPage ? new SolidColorBrush(Color.FromRgb(241, 245, 251)) : Brushes.Transparent;
        OptionsNavButton.Background = page == OptionsPage ? new SolidColorBrush(Color.FromRgb(241, 245, 251)) : Brushes.Transparent;
        AboutNavButton.Background = page == AboutPage ? new SolidColorBrush(Color.FromRgb(241, 245, 251)) : Brushes.Transparent;
    }

    private bool EventMatches(object item)
    {
        if (item is not MonitorEvent row) return false;
        var filter = (EventFilterCombo.SelectedItem as ComboBoxItem)?.Content?.ToString();
        if (!string.IsNullOrWhiteSpace(filter) && filter != "All events" && row.Type != filter) return false;
        var query = EventSearchBox?.Text?.Trim();
        return string.IsNullOrWhiteSpace(query) || Contains(row.Type, query) || Contains(row.Details, query) || Contains(row.Ip, query) || Contains(row.Mac, query);
    }

    private void EventFilterCombo_SelectionChanged(object sender, SelectionChangedEventArgs e) => _eventsView?.Refresh();
    private void EventSearchBox_TextChanged(object sender, TextChangedEventArgs e) => _eventsView?.Refresh();

    private void ClearEvents_Click(object sender, RoutedEventArgs e) => _events.Clear();

    private void SelectAllEvents_Click(object sender, RoutedEventArgs e) => EventsGrid.SelectAll();

    private void InvertEventsSelection_Click(object sender, RoutedEventArgs e)
    {
        var selected = EventsGrid.SelectedItems.Cast<object>().ToHashSet();
        EventsGrid.UnselectAll();
        foreach (var item in EventsGrid.Items.Cast<object>().Where(item => !selected.Contains(item)))
            EventsGrid.SelectedItems.Add(item);
    }

    private void EventInfo_Click(object sender, RoutedEventArgs e)
    {
        if (EventsGrid.SelectedItem is not MonitorEvent row) return;
        MessageBox.Show(this,
            $"IP address: {row.Ip}\nMAC address: {row.Mac}\nEvent: {row.Type}\nTime: {row.Timestamp:yyyy-MM-dd HH:mm:ss}\n\n{row.Details}",
            "IP details", MessageBoxButton.OK, MessageBoxImage.Information);
    }

    private void CopySelectedEvents_Click(object sender, RoutedEventArgs e)
    {
        var rows = EventsGrid.SelectedItems.Cast<MonitorEvent>().ToList();
        if (rows.Count == 0 && EventsGrid.SelectedItem is MonitorEvent selected) rows.Add(selected);
        if (rows.Count == 0) return;
        Clipboard.SetText(string.Join(Environment.NewLine, rows.Select(row =>
            $"{row.Timestamp:yyyy-MM-dd HH:mm:ss}\t{row.Type}\t{row.Ip}\t{row.Mac}\t{row.Details}")));
    }

    private void CopyEventIp_Click(object sender, RoutedEventArgs e)
    {
        if (EventsGrid.SelectedItem is MonitorEvent row && !string.IsNullOrWhiteSpace(row.Ip)) Clipboard.SetText(row.Ip);
    }

    private void RefreshLogs_Click(object sender, RoutedEventArgs e) => RefreshLogs();

    private void RefreshLogs()
    {
        var directory = string.IsNullOrWhiteSpace(_activeLogDirectory)
            ? Environment.ExpandEnvironmentVariables(_settings.LogDirectory)
            : _activeLogDirectory;
        if (string.IsNullOrWhiteSpace(directory)) return;

        var previous = LogFileCombo.SelectedItem as LogFileInfo;
        List<LogFileInfo> files;
        try
        {
            files = Directory.Exists(directory)
                ? Directory.GetFiles(directory, "log-*.txt")
                    .Select(path => new LogFileInfo(Path.GetFileName(path), path, File.GetLastWriteTime(path)))
                    .OrderByDescending(file => file.LastWriteTime)
                    .ToList()
                : new List<LogFileInfo>();
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            files = new List<LogFileInfo>();
            SetStatus($"Could not list log files: {ex.Message}", isRunning: _sniffer.IsRunning, error: true);
        }

        LogFileCombo.SelectionChanged -= LogFileCombo_SelectionChanged;
        LogFileCombo.ItemsSource = files;
        LogFileCombo.SelectedItem = files.FirstOrDefault(file => previous is not null && file.Path == previous.Path) ?? files.FirstOrDefault();
        LogFileCombo.SelectionChanged += LogFileCombo_SelectionChanged;
        LoadSelectedLog();
    }

    private void LogFileCombo_SelectionChanged(object sender, SelectionChangedEventArgs e) => LoadSelectedLog();

    private void LoadSelectedLog()
    {
        _logEntries.Clear();
        if (LogFileCombo.SelectedItem is not LogFileInfo file || !File.Exists(file.Path))
        {
            _logView?.Refresh();
            return;
        }

        try
        {
            foreach (var line in File.ReadLines(file.Path))
            {
                if (line.Length < 25 || !DateTime.TryParseExact(line[..23], "yyyy-MM-dd HH:mm:ss.fff", CultureInfo.InvariantCulture, DateTimeStyles.AssumeLocal, out var timestamp))
                    continue;
                var remainder = line[24..];
                var separator = remainder.IndexOf(' ');
                var operation = separator < 0 ? remainder : remainder[..separator];
                var details = separator < 0 ? string.Empty : remainder[(separator + 1)..];
                _logEntries.Add(new ArpLogEntry
                {
                    Timestamp = timestamp,
                    Type = operation switch { "REQ" => "ARP request", "RSP" => "ARP response", _ => "ARP packet" },
                    Details = details,
                    RawLine = line,
                });
            }
        }
        catch (IOException ex)
        {
            SetStatus($"Could not read log: {ex.Message}", isRunning: _sniffer.IsRunning, error: true);
        }
        _logView?.Refresh();
    }

    private bool LogMatches(object item)
    {
        if (item is not ArpLogEntry row) return false;
        var query = LogSearchBox?.Text?.Trim();
        return string.IsNullOrWhiteSpace(query) || Contains(row.Type, query) || Contains(row.Details, query) || Contains(row.RawLine, query);
    }

    private void LogSearchBox_TextChanged(object sender, TextChangedEventArgs e) => _logView?.Refresh();

    private void OpenLogFolder_Click(object sender, RoutedEventArgs e)
    {
        var directory = string.IsNullOrWhiteSpace(_activeLogDirectory)
            ? Environment.ExpandEnvironmentVariables(_settings.LogDirectory)
            : _activeLogDirectory;
        Directory.CreateDirectory(directory);
        Process.Start(new ProcessStartInfo(directory) { UseShellExecute = true });
    }

    private bool HostMatches(object item)
    {
        if (item is not ArpRow row || ShowMultiIpCheck?.IsChecked != true) return true;
        var tableRows = _table?.Rows;
        return tableRows is not null && tableRows.Count(other => string.Equals(other.MacAddress, row.MacAddress, StringComparison.OrdinalIgnoreCase)) > 1;
    }

    private void ShowMultiIpCheck_Changed(object sender, RoutedEventArgs e) => _arpView?.Refresh();

    private void ClearButton_Click(object sender, RoutedEventArgs e) => ClearAllRows();

    private void ClearAllRows()
    {
        _table?.Clear();
        Interlocked.Exchange(ref _alertCount, 0);
        _arpView?.Refresh();
    }

    private void HostInfo_Click(object sender, RoutedEventArgs e)
    {
        if (ArpGrid.SelectedItem is not ArpRow row) return;
        MessageBox.Show(this,
            $"IP address: {row.IpAddress}\nMAC address: {row.MacAddress}\nFirst seen: {row.FirstSeen:yyyy-MM-dd HH:mm:ss}\nLast update: {row.LastSeen:yyyy-MM-dd HH:mm:ss}\nPackets: {row.PacketCount}\nAlert: {(string.IsNullOrEmpty(row.Alert) ? "None" : row.Alert)}\n{row.AlertDetail}",
            "Host details", MessageBoxButton.OK, MessageBoxImage.Information);
    }

    private void CopyHostIp_Click(object sender, RoutedEventArgs e)
    {
        if (ArpGrid.SelectedItem is ArpRow row) Clipboard.SetText(row.IpAddress);
    }

    private void CopyHostMac_Click(object sender, RoutedEventArgs e)
    {
        if (ArpGrid.SelectedItem is ArpRow row) Clipboard.SetText(row.MacAddress);
    }

    private void DeleteSelectedHosts_Click(object sender, RoutedEventArgs e)
    {
        foreach (var row in ArpGrid.SelectedItems.Cast<ArpRow>().ToList()) _table?.Remove(row.IpAddress);
        _arpView?.Refresh();
    }

    private void SaveListMenuItem_Click(object sender, RoutedEventArgs e)
    {
        if (_table is null)
        {
            MessageBox.Show(this, "No data to save — start capture first.", "ArpMonitor",
                MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        var dialog = new Microsoft.Win32.SaveFileDialog
        {
            Title = "Save ARP snapshot",
            FileName = $"arp-snapshot-{DateTime.Now:yyyyMMdd-HHmmss}",
            DefaultExt = ".txt",
            Filter = "Plain text (*.txt)|*.txt|All files (*.*)|*.*",
            AddExtension = true,
        };
        if (dialog.ShowDialog(this) != true) return;

        try
        {
            TableExporter.Write(dialog.FileName, _table.Snapshot(), (int)Interlocked.Read(ref _alertCount));
            SetStatus($"Saved snapshot: {Path.GetFileName(dialog.FileName)}", isRunning: _sniffer.IsRunning);
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, $"Failed to save: {ex.Message}", "ArpMonitor",
                MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }

    private void BrowseLogDirectory_Click(object sender, RoutedEventArgs e)
    {
        var dialog = new Microsoft.Win32.OpenFolderDialog
        {
            Title = "Choose the folder where ARP log files are stored",
            InitialDirectory = string.IsNullOrWhiteSpace(LogDirectoryBox.Text)
                ? Environment.ExpandEnvironmentVariables(_settings.LogDirectory)
                : Environment.ExpandEnvironmentVariables(LogDirectoryBox.Text),
        };
        if (dialog.ShowDialog(this) == true)
            LogDirectoryBox.Text = dialog.FolderName;
    }

    private void ApplyOptions_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            _settings = ReadSettingsFromControls();
            SaveSettings(_settings);
            _activeLogDirectory = Environment.ExpandEnvironmentVariables(_settings.LogDirectory);
            RefreshLogs();
            SetStatus(_sniffer.IsRunning
                ? "Options saved. Capture and log size changes apply after restart."
                : "Options saved.", isRunning: _sniffer.IsRunning);
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, $"Could not save options: {ex.Message}", "ArpMonitor",
                MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }

    private AppSettings ReadSettingsFromControls()
    {
        var settings = _settings;
        settings.WindowMinutes = ParseBounded(WindowMinutesBox.Text, 30, 1, 10080);
        settings.MaxLogSizeMb = ParseBounded(MaxLogSizeBox.Text, 50, 1, 4096);
        settings.LogDirectory = string.IsNullOrWhiteSpace(LogDirectoryBox.Text)
            ? @"%LOCALAPPDATA%\ArpMonitor"
            : LogDirectoryBox.Text.Trim();
        settings.Promiscuous = PromiscuousCheck.IsChecked == true;
        settings.IncludeLinkLocal = IncludeLinkLocalCheck.IsChecked == true;
        settings.TrackActivity = TrackActivityCheck.IsChecked == true;
        settings.TrackNewStation = TrackNewStationCheck.IsChecked == true;
        settings.TrackMacChange = TrackMacChangeCheck.IsChecked == true;
        settings.TrackMismatch = TrackMismatchCheck.IsChecked == true;
        settings.LogRoutineCheck = LogRoutineCheck.IsChecked == true;
        settings.ShowPopupBalloon = ShowPopupCheck.IsChecked == true;
        settings.PlaySound = PlaySoundCheck.IsChecked == true;
        settings.InterfaceName = (InterfaceCombo.SelectedItem as InterfaceInfo)?.Device.Name ?? string.Empty;
        return settings;
    }

    private void ApplySettingsToControls()
    {
        WindowMinutesBox.Text = _settings.WindowMinutes.ToString(CultureInfo.InvariantCulture);
        MaxLogSizeBox.Text = _settings.MaxLogSizeMb.ToString(CultureInfo.InvariantCulture);
        LogDirectoryBox.Text = _settings.LogDirectory;
        PromiscuousCheck.IsChecked = _settings.Promiscuous;
        IncludeLinkLocalCheck.IsChecked = _settings.IncludeLinkLocal;
        TrackActivityCheck.IsChecked = _settings.TrackActivity;
        TrackNewStationCheck.IsChecked = _settings.TrackNewStation;
        TrackMacChangeCheck.IsChecked = _settings.TrackMacChange;
        TrackMismatchCheck.IsChecked = _settings.TrackMismatch;
        LogRoutineCheck.IsChecked = _settings.LogRoutineCheck;
        ShowPopupCheck.IsChecked = _settings.ShowPopupBalloon;
        PlaySoundCheck.IsChecked = _settings.PlaySound;
    }

    private static int ParseBounded(string text, int fallback, int min, int max)
        => int.TryParse(text, NumberStyles.Integer, CultureInfo.InvariantCulture, out var value)
            ? Math.Clamp(value, min, max)
            : fallback;

    private static string SettingsPath
        => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "ArpMonitor", "appsettings.json");

    private static AppSettings LoadSettings()
    {
        var path = File.Exists(SettingsPath) ? SettingsPath : Path.Combine(AppContext.BaseDirectory, "appsettings.json");
        if (!File.Exists(path)) return new AppSettings();
        try
        {
            return JsonSerializer.Deserialize<AppSettings>(File.ReadAllText(path)) ?? new AppSettings();
        }
        catch
        {
            return new AppSettings();
        }
    }

    private static void SaveSettings(AppSettings settings)
    {
        var directory = Path.GetDirectoryName(SettingsPath)!;
        Directory.CreateDirectory(directory);
        File.WriteAllText(SettingsPath, JsonSerializer.Serialize(settings, new JsonSerializerOptions { WriteIndented = true }));
    }

    private static bool Contains(string? value, string query)
        => value?.Contains(query, StringComparison.OrdinalIgnoreCase) == true;
}

public sealed class AppSettings
{
    public int WindowMinutes { get; set; } = 30;
    public int UiRefreshMs { get; set; } = 250;
    public int MaxLogSizeMb { get; set; } = 50;
    public string LogDirectory { get; set; } = @"%LOCALAPPDATA%\ArpMonitor";
    public string AutoSelectInterfaceSubstring { get; set; } = "Ethernet";
    public string InterfaceName { get; set; } = string.Empty;
    public bool Promiscuous { get; set; } = true;
    public bool IncludeLinkLocal { get; set; }
    public bool TrackActivity { get; set; } = true;
    public bool TrackNewStation { get; set; } = true;
    public bool TrackMacChange { get; set; } = true;
    public bool TrackMismatch { get; set; } = true;
    public bool LogRoutineCheck { get; set; } = true;
    public bool ShowPopupBalloon { get; set; } = true;
    public bool PlaySound { get; set; }
}

public sealed class MonitorEvent
{
    public DateTime Timestamp { get; init; }
    public string Type { get; init; } = string.Empty;
    public string Details { get; init; } = string.Empty;
    public string Ip { get; init; } = string.Empty;
    public string Mac { get; init; } = string.Empty;
}

public sealed class ArpLogEntry
{
    public DateTime Timestamp { get; init; }
    public string Type { get; init; } = string.Empty;
    public string Details { get; init; } = string.Empty;
    public string RawLine { get; init; } = string.Empty;
}

public sealed record LogFileInfo(string DisplayName, string Path, DateTime LastWriteTime);
