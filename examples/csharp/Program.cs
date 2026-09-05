using System;
using System.Runtime.InteropServices;
using System.Text;

namespace LicenseVerifyExample;

public static class LicenseVerify
{
    private const string LibName = "license_verify.dll";

    // 生成紧凑机器码（board_hash:disk_hash），供提交给管理员签发，可直接作为母端 license-master issue --mid 参数。
    // 注：GenerateMachineCode 的 64 位全码仅用于展示/核对，不适合直接提交签发。
    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int GenerateMachineCodeEx(StringBuilder outBuffer, int bufferSize);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int VerifyLicense(string licenseKey, string? machineCode);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int VerifyLicenseFile(string filePath);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int GetLastErrorMsg(StringBuilder outBuffer, int bufferSize);

    public static string GetMachineCode()
    {
        var sb = new StringBuilder(256);
        int len = GenerateMachineCodeEx(sb, sb.Capacity);
        if (len < 0) throw new Exception("生成机器码失败: " + GetError());
        return sb.ToString(0, len - 1);
    }

    public static bool Verify(string licenseKey)
        => VerifyLicense(licenseKey, null) == 1;

    public static string GetError()
    {
        var sb = new StringBuilder(512);
        GetLastErrorMsg(sb, sb.Capacity);
        return sb.ToString();
    }

    public static void Main()
    {
        Console.OutputEncoding = Encoding.UTF8;
        Console.WriteLine("=== 激活码验证示例 (C#) ===");

        try
        {
            string code = GetMachineCode();
            Console.WriteLine($"本机机器码: {code}");
            Console.WriteLine("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。");
        }
        catch (Exception e) { Console.WriteLine(e.Message); }

        Console.Write("请输入激活码（回车跳过）: ");
        string? key = Console.ReadLine();
        if (!string.IsNullOrEmpty(key))
        {
            int result = VerifyLicense(key, null);
            Console.WriteLine($"验证结果: {result} ({ResultText(result)})");
            if (result != 1) Console.WriteLine("错误详情: " + GetError());
        }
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
