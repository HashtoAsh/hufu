// 激活码验证示例 (Go)
// 运行前请将 license_verify.dll (Windows) / liblicense_verify.so (Linux) / liblicense_verify.dylib (macOS)
// 放到本目录，并将 crates/ffi/include/license_verify.h 复制到本目录或通过 CFLAGS -I 指定。
// 构建: go build
package main

/*
#cgo CFLAGS: -I../../crates/ffi/include
#cgo LDFLAGS: -L. -llicense_verify
#include <stdlib.h>
#include "license_verify.h"
*/
import "C"

import (
	"fmt"
	"os"
	"strings"
	"unsafe"
)

func getError() string {
	buf := C.malloc(C.size_t(512))
	defer C.free(buf)
	n := C.GetLastErrorMsg((*C.char)(buf), C.int(512))
	if n <= 0 {
		return ""
	}
	return C.GoStringN((*C.char)(buf), C.int(n-1))
}

func getMachineCode() (string, error) {
	buf := C.malloc(C.size_t(256))
	defer C.free(buf)
	// GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），
	// 供提交给管理员签发，可直接作为母端 license-master issue --mid 参数。
	n := C.GenerateMachineCodeEx((*C.char)(buf), C.int(256))
	if n < 0 {
		return "", fmt.Errorf("生成机器码失败: %s", getError())
	}
	// n 为写入字节数（含结尾 '\0'），取 n-1 字节避免把 NUL 带进字符串
	return C.GoStringN((*C.char)(buf), C.int(n-1)), nil
}

func verify(key string) int {
	cs := C.CString(key)
	defer C.free(unsafe.Pointer(cs))
	return int(C.VerifyLicense(cs, nil))
}

func main() {
	code, err := getMachineCode()
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}

	if len(os.Args) > 1 && os.Args[1] == "--machine-code" {
		fmt.Println(code)
		return
	}

	fmt.Println("=== 激活码验证示例 (Go) ===")
	fmt.Println("本机机器码:", code)
	fmt.Println("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。")

	var key string
	if len(os.Args) > 1 {
		key = strings.TrimSpace(os.Args[1])
	} else {
		fmt.Print("请输入激活码（回车跳过）: ")
		fmt.Scanln(&key)
		if key == "" {
			return
		}
	}

	result := verify(key)
	texts := map[int]string{
		1: "通过", 0: "未激活", -1: "机器不匹配", -2: "签名无效",
		-3: "已过期", -4: "重放检测", -5: "状态文件异常", -100: "其他错误",
	}
	fmt.Printf("验证结果: %d (%s)\n", result, texts[result])
	if result != 1 {
		fmt.Println("错误详情:", getError())
		os.Exit(2)
	}
}
