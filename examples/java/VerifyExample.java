import com.sun.jna.Library;
import com.sun.jna.Native;
import java.nio.charset.StandardCharsets;
import java.util.Scanner;

/**
 * 激活码验证示例 (Java)
 *
 * 第三方依赖说明：JNA (net.java.dev.jna:jna) 采用 Apache-2.0 / LGPL-2.1+ 双许可，
 * 本示例选择 Apache-2.0 许可条款调用其公开接口。
 * 运行前请将 license_verify.dll (Windows) / liblicense_verify.so (Linux) / liblicense_verify.dylib (macOS)
 * 放到工作目录或 java.library.path。
 */
public class VerifyExample {

    public interface LicenseVerify extends Library {
        // 生成紧凑机器码（board_hash:disk_hash），供提交给管理员签发，可直接作为母端 license-master issue --mid 参数。
        // 注：GenerateMachineCode 的 64 位全码仅用于展示/核对，不适合直接提交签发。
        int GenerateMachineCodeEx(byte[] outBuffer, int bufferSize);
        int VerifyLicense(String licenseKey, String machineCode);
        int ActivateLicense(String licenseKey, String machineCode);
        int VerifyLicenseFile(String filePath);
        int GetLastErrorMsg(byte[] outBuffer, int bufferSize);
    }

    static String readCString(byte[] buf) {
        int len = 0;
        while (len < buf.length && buf[len] != 0) len++;
        return new String(buf, 0, len, StandardCharsets.UTF_8);
    }

    public static void main(String[] args) {
        LicenseVerify lib = Native.load("license_verify", LicenseVerify.class);

        byte[] buf = new byte[256];
        int n = lib.GenerateMachineCodeEx(buf, buf.length);
        if (n < 0) {
            byte[] err = new byte[512];
            lib.GetLastErrorMsg(err, err.length);
            System.err.println("生成机器码失败: " + readCString(err));
            System.exit(1);
        }
        String code = readCString(buf);

        if (args.length > 0 && "--machine-code".equals(args[0])) {
            System.out.println(code);
            return;
        }

        System.out.println("=== 激活码验证示例 (Java) ===");
        System.out.println("本机机器码: " + code);
        System.out.println("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。");

        String key;
        if (args.length > 0) {
            key = args[0].trim();
        } else {
            Scanner sc = new Scanner(System.in, "UTF-8");
            System.out.print("请输入激活码（回车跳过）: ");
            key = sc.hasNextLine() ? sc.nextLine().trim() : "";
            if (key.isEmpty()) return;
        }

        int result = lib.VerifyLicense(key, null);
        String text;
        switch (result) {
            case 1: text = "通过"; break;
            case 0: text = "未激活"; break;
            case -1: text = "机器不匹配"; break;
            case -2: text = "签名无效"; break;
            case -3: text = "已过期"; break;
            case -4: text = "重放检测"; break;
            case -5: text = "状态文件异常"; break;
            default: text = "其他错误";
        }
        System.out.println("验证结果: " + result + " (" + text + ")");
        if (result != 1) {
            byte[] err = new byte[512];
            lib.GetLastErrorMsg(err, err.length);
            System.out.println("错误详情: " + readCString(err));
            System.exit(2);
        }
    }
}
