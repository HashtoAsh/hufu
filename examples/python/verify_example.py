"""激活码验证示例 (Python)

运行前请将 license_verify.dll (Windows) / liblicense_verify.so (Linux) / liblicense_verify.dylib (macOS)
复制到本目录或加入系统动态库搜索路径。
依赖：仅 Python 标准库 ctypes。

用法：
  python verify_example.py                  # 交互式运行
  python verify_example.py --machine-code   # 仅输出本机紧凑机器码
  python verify_example.py <激活码>          # 非交互式验证激活码（验证失败退出码为非 0）
"""
from ctypes import CDLL, c_char_p, c_int, create_string_buffer
import os
import sys


def load_lib():
    if sys.platform == "win32":
        lib_name = "license_verify.dll"
    elif sys.platform == "darwin":
        lib_name = "liblicense_verify.dylib"
    else:
        lib_name = "liblicense_verify.so"

    here = os.path.dirname(os.path.abspath(__file__))
    lib = None
    for path in (os.path.join(here, lib_name), lib_name):
        if os.path.exists(path):
            lib = CDLL(path)
            break
    if lib is None:
        lib = CDLL(lib_name)

    # 显式声明 64 位安全的 C ABI 签名，防止指针在 64 位进程中被截断为 32 位 int
    lib.GenerateMachineCode.argtypes = [c_char_p, c_int]
    lib.GenerateMachineCode.restype = c_int

    lib.GenerateMachineCodeEx.argtypes = [c_char_p, c_int]
    lib.GenerateMachineCodeEx.restype = c_int

    lib.VerifyLicense.argtypes = [c_char_p, c_char_p]
    lib.VerifyLicense.restype = c_int

    lib.ActivateLicense.argtypes = [c_char_p, c_char_p]
    lib.ActivateLicense.restype = c_int

    lib.VerifyLicenseFile.argtypes = [c_char_p]
    lib.VerifyLicenseFile.restype = c_int

    lib.GetLastErrorMsg.argtypes = [c_char_p, c_int]
    lib.GetLastErrorMsg.restype = c_int
    return lib


def get_error(lib) -> str:
    buf = create_string_buffer(512)
    lib.GetLastErrorMsg(buf, 512)
    return buf.value.decode("utf-8", errors="replace")


def get_machine_code(lib) -> str:
    buf = create_string_buffer(256)
    n = lib.GenerateMachineCodeEx(buf, 256)
    if n < 0:
        raise RuntimeError(get_error(lib))
    return buf.value.decode("utf-8")


def main() -> int:
    lib = load_lib()

    try:
        machine_code = get_machine_code(lib)
    except RuntimeError as err:
        print("生成机器码失败:", err, file=sys.stderr)
        return 1

    if len(sys.argv) > 1 and sys.argv[1] == "--machine-code":
        print(machine_code)
        return 0

    print("=== 激活码验证示例 (Python) ===")
    print("本机机器码:", machine_code)
    print("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。")

    if len(sys.argv) > 1:
        key = sys.argv[1].strip()
    else:
        key = input("请输入激活码（回车跳过）: ").strip()
        if not key:
            return 0

    result = lib.VerifyLicense(key.encode("utf-8"), None)
    texts = {
        1: "通过",
        0: "未激活",
        -1: "机器不匹配",
        -2: "签名无效",
        -3: "已过期",
        -4: "重放检测",
        -5: "状态文件异常",
        -100: "其他错误",
    }
    print(f"验证结果: {result} ({texts.get(result, '未知')})")
    if result != 1:
        print("错误详情:", get_error(lib))
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
