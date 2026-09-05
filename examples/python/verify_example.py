"""激活码验证示例 (Python)

运行前请将 license_verify.dll 复制到本目录，并将其加入 PATH 或同目录。
依赖：仅标准库 ctypes。
"""
from ctypes import CDLL, c_char_p, c_int, create_string_buffer
import os
import sys


def load_lib():
    lib_name = "license_verify.dll" if sys.platform == "win32" else "liblicense_verify.so"
    # 优先从示例目录加载
    here = os.path.dirname(os.path.abspath(__file__))
    for path in (os.path.join(here, lib_name), lib_name):
        if os.path.exists(path):
            return CDLL(path)
    return CDLL(lib_name)  # 交给系统 PATH 解析


def main():
    lib = load_lib()

    # 生成紧凑机器码（board_hash:disk_hash，供提交给管理员签发；可直接作为母端 license-master issue --mid 参数）
    buf = create_string_buffer(256)
    n = lib.GenerateMachineCodeEx(buf, 256)
    if n < 0:
        err = get_error(lib)
        print("生成机器码失败:", err)
        return
    machine_code = buf.value.decode()
    print("=== 激活码验证示例 (Python) ===")
    print("本机机器码:", machine_code)
    print("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。")

    key = input("请输入激活码（回车跳过）: ").strip()
    if not key:
        return
    result = lib.VerifyLicense(key.encode(), None)
    texts = {
        1: "通过", 0: "未激活", -1: "机器不匹配", -2: "签名无效",
        -3: "已过期", -4: "重放检测", -5: "状态文件异常", -100: "其他错误",
    }
    print(f"验证结果: {result} ({texts.get(result, '未知')})")
    if result != 1:
        print("错误详情:", get_error(lib))


def get_error(lib):
    buf = create_string_buffer(512)
    lib.GetLastErrorMsg(buf, 512)
    return buf.value.decode()


if __name__ == "__main__":
    main()
