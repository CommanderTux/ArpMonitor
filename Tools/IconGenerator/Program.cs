using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;

// Run this once to generate app.ico for the ArpMonitor project.
//   dotnet run --project Tools/IconGenerator
// Produces ./app.ico with 16, 32, 48, and 256 px layers.
//
// The motif: a stylised ARP packet — two rounded "host" rectangles
// linked by an arrow over a dark navy background. Reads clearly at
// 16px in the taskbar and Windows Explorer list views.

if (File.Exists("app.ico")) File.Delete("app.ico");

var sizes = new[] { 16, 32, 48, 64, 128, 256 };
var images = new List<Bitmap>();

foreach (var size in sizes)
{
    var bmp = new Bitmap(size, size, PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(bmp))
    {
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
        g.Clear(Color.Transparent);

        // Background: dark navy circle (so the icon looks like a badge,
        // not a square blob, in the Windows taskbar).
        using var bg = new SolidBrush(Color.FromArgb(255, 18, 28, 46));
        g.FillEllipse(bg, 0, 0, size - 1, size - 1);

        // Two host rectangles, scaled to the icon size.
        float s = size;
        float pad = s * 0.20f;
        float boxW = s * 0.22f;
        float boxH = s * 0.32f;
        float leftX = pad;
        float rightX = s - pad - boxW;
        float yMid = (s - boxH) / 2f;

        using var host = new SolidBrush(Color.FromArgb(255, 86, 200, 130));
        g.FillRectangle(host, leftX, yMid, boxW, boxH);
        g.FillRectangle(host, rightX, yMid, boxW, boxH);

        // Arrow shaft between them.
        float arrowY = s / 2f;
        float arrowStartX = leftX + boxW + s * 0.04f;
        float arrowEndX = rightX - s * 0.04f;

        using var pen = new Pen(Color.FromArgb(255, 240, 220, 90), Math.Max(1f, s * 0.07f));
        pen.StartCap = LineCap.Round;
        pen.EndCap = LineCap.Round;
        g.DrawLine(pen, arrowStartX, arrowY, arrowEndX, arrowY);

        // Arrowhead.
        float headSize = s * 0.10f;
        using var headBrush = new SolidBrush(Color.FromArgb(255, 240, 220, 90));
        var head = new PointF[]
        {
            new(arrowEndX, arrowY),
            new(arrowEndX - headSize, arrowY - headSize * 0.55f),
            new(arrowEndX - headSize, arrowY + headSize * 0.55f),
        };
        g.FillPolygon(headBrush, head);

        // Tiny dot above the arrow to suggest a packet.
        using var dot = new SolidBrush(Color.FromArgb(255, 240, 220, 90));
        float dotR = s * 0.05f;
        g.FillEllipse(dot, (s / 2f) - dotR, arrowY - s * 0.18f - dotR, dotR * 2, dotR * 2);
    }
    images.Add(bmp);
}

// Pack into a single .ico with multiple resolutions.
// ICO layout:
//   ICONDIR header (6 bytes): reserved(2) + type(2) + count(2)
//   ICONDIRENTRY[count] (16 bytes each): w(1) + h(1) + colors(1) +
//                                        reserved(1) + planes(2) + bpp(2) +
//                                        size(4) + offset(4)
//   PNG data for each layer, in the order the entries appear.
//
// We pre-encode each PNG into a memory buffer so we know its byte size
// before laying out the file.
var pngBuffers = new byte[images.Count][];
for (int i = 0; i < images.Count; i++)
{
    using var ms = new MemoryStream();
    images[i].Save(ms, ImageFormat.Png);
    pngBuffers[i] = ms.ToArray();
}

// Compute each PNG's starting offset inside the final file.
// ICONDIR (6) + N * ICONDIRENTRY (16) precedes the first PNG.
const int ICONDIR_SIZE = 6;
const int ICONDIRENTRY_SIZE = 16;
long pngStart = ICONDIR_SIZE + images.Count * ICONDIRENTRY_SIZE;

var offsets = new uint[images.Count];
long runningOffset = pngStart;
for (int i = 0; i < images.Count; i++)
{
    offsets[i] = (uint)runningOffset;
    runningOffset += pngBuffers[i].Length;
}

using var fs = new FileStream("app.ico", FileMode.Create);
using var bw = new BinaryWriter(fs);

// ICONDIR
bw.Write((ushort)0);     // reserved
bw.Write((ushort)1);     // type = 1 (icon)
bw.Write((ushort)images.Count);

// ICONDIRENTRY array
for (int i = 0; i < images.Count; i++)
{
    var size = images[i].Width;
    bw.Write((byte)(size == 256 ? 0 : size));   // width  (0 means 256)
    bw.Write((byte)(size == 256 ? 0 : size));   // height (0 means 256)
    bw.Write((byte)0);                          // palette color count
    bw.Write((byte)0);                          // reserved
    bw.Write((ushort)1);                        // color planes
    bw.Write((ushort)32);                       // bits per pixel
    bw.Write((uint)pngBuffers[i].Length);       // image data size
    bw.Write(offsets[i]);                       // image data offset
}

// PNG payloads
foreach (var buf in pngBuffers)
    bw.Write(buf);

bw.Flush();
foreach (var img in images) img.Dispose();

Console.WriteLine($"Wrote app.ico with {images.Count} layers: {string.Join(", ", sizes)} px");