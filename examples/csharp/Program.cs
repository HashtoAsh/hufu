using System;
using System.Runtime.InteropServices;
using System.Text;

namespace LicenseVerifyExample;

public static class LicenseVerify
{
    private const string LibName = "license_verify";

    // 生成紧凑机器码（board_hash:disk_hash），供提交给管理员签发，可直接作为母端 license-master issue --mid 参数。
    // 注：GenerateMachineCode 的 64 位全码仅用于展示/核对，不适合直接提交签发。
    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int GenerateMachineCodeEx(byte[] outBuffer, int bufferSize);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    public static extern int VerifyLicense(
        [MarshalAs(UnmanagedType.LPUTF8Str)] string licenseKey,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string? machineCode);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    public static extern int ActivateLicense(
        [MarshalAs(UnmanagedType.LPUTF8Str)] string licenseKey,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string? machineCode);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    public static extern int VerifyLicenseFile(
        [MarshalAs(UnmanagedType.LPUTF8Str)] string filePath);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int GetLastErrorMsg(byte[] outBuffer, int bufferSize);

    private static string DecodeCString(byte[] buf, int writtenWithNul)
    {
        int len = Math.Max(0, writtenWithNul - 1);
        return Encoding.UTF8.GetString(buf, 0, len);
    }

    public static string GetMachineCode()
    {
        var buf = new byte[256];
        int len = GenerateMachineCodeEx(buf, buf.Length);
        if (len < 0) throw new Exception("生成机器码失败: " + GetError());
        return DecodeCString(buf, len);
    }

    public static bool Verify(string licenseKey)
        => VerifyLicense(licenseKey, null) == 1;

    public static string GetError()
    {
        var buf = new byte[512];
        int len = GetLastErrorMsg(buf, buf.Length);
        return len > 0 ? DecodeCString(buf, len) : string.Empty;
    }

    public static int Main(string[] args)
    {
        Console.OutputEncoding = Encoding.UTF8;

        string code;
        try
        {
            code = GetMachineCode();
        }
        catch (Exception e)
        {
            Console.Error.WriteLine(e.Message);
            return 1;
        }

        if (args.Length > 0 && args[0] == "--machine-code")
        {
            Console.WriteLine(code);
            return 0;
        }

        Console.WriteLine("=== 激活码验证示例 (C#) ===");
        Console.WriteLine($"本机机器码: {code}");
        Console.WriteLine("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。");

        string? key;
        if (args.Length > 0)
        {
            key = args[0].Trim();
        }
        else
        {
            Console.Write("请输入激活码（回车跳过）: ");
            key = Console.ReadLine();
            if (string.IsNullOrEmpty(key)) return 0;
        }

        int result = VerifyLicense(key, null);
        Console.WriteLine($"验证结果: {result} ({ResultText(result)})");
        if (result != 1)
        {
            Console.WriteLine("错误详情: " + GetError());
            return 2;
        }
        return 0;
    }

    private static string ResultText(int code) => code switch
    {
        1 => "通过",
        0 => "未激活",
        -1 => "机器不匹配",
        -2 => "签名无效",
        -3 => "已过期",
        -4 => "重放检测",
        -5 => "状态文件异常",
        _ => "其他错误",
    };
}
