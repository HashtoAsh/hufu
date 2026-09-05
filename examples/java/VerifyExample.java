import com.sun.jna.Library;
import com.sun.jna.Native;
import com.sun.jna.Pointer;
import com.sun.jna.ptr.IntByReference;
import java.nio.charset.StandardCharsets;
import java.util.Scanner;

/**
 * 激活码验证示例 (Java)
 *
 * 依赖 JNA: org/net/java/dev/jna/jna
 * 运行前请将 license_verify.dll 放到工作目录或 java.library.path。
 */
public class VerifyExample {

    public interface LicenseVerify extends Library {
        // 生成紧凑机器码（board_hash:disk_hash），供提交给管理员签发，可直接作为母端 license-master issue --mid 参数。
        // 注：GenerateMachineCode 的 64 位全码仅用于展示/核对，不适合直接提交签发。
        int GenerateMachineCodeEx(byte[] outBuffer, int bufferSize);
        int VerifyLicense(String licenseKey, String machineCode);
        int GetLastErrorMsg(byte[] outBuffer, int bufferSize);
    }

    static String readCString(byte[] buf) {
        int len = 0;
        while (len < buf.length && buf[len] != 0) len++;
        return new String(buf, 0, len, StandardCharsets.UTF_8);
    }

    public static void main(String[] args) {
        LicenseVerify lib = Native.load("license_verify", LicenseVerify.class);

        System.out.println("=== 激活码验证示例 (Java) ===");

        byte[] buf = new byte[256];
        int n = lib.GenerateMachineCodeEx(buf, buf.length);
        if (n < 0) {
            byte[] err = new byte[512];
            lib.GetLastErrorMsg(err, err.length);
            System.out.println("生成机器码失败: " + readCString(err));
            return;
        }
        String code = readCString(buf);
        System.out.println("本机机器码: " + code);
        System.out.println("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。");

        Scanner sc = new Scanner(System.in, "UTF-8");
        System.out.print("请输入激活码（回车跳过）: ");
        String key = sc.nextLine().trim();
        if (key.isEmpty()) return;

        int result = lib.VerifyLicense(key, null);
        String[] texts = {"", "通过", "未激活"};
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
        }
    }
}
