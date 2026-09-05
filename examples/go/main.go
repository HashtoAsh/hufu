// 激活码验证示例 (Go)
// 运行前请将 license_verify.dll 放到本目录。
// 构建: go build
package main

/*
#cgo LDFLAGS: -L. -llicense_verify
#include <stdlib.h>
#include "license_verify.h"

// 通过 cgo 间接调用，避免直接暴露 C 符号到 Go 包级
*/
import "C"

import (
	"fmt"
	"unsafe"
)

func getMachineCode() (string, error) {
	buf := C.malloc(C.size_t(256))
	defer C.free(buf)
	// GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），
	// 供提交给管理员签发，可直接作为母端 license-master issue --mid 参数。
	n := C.GenerateMachineCodeEx((*C.char)(buf), C.int(256))
	if n < 0 {
		return "", fmt.Errorf("生成机器码失败")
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
	fmt.Println("=== 激活码验证示例 (Go) ===")
	code, err := getMachineCode()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("本机机器码:", code)
	fmt.Println("请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。")

	fmt.Print("请输入激活码（回车跳过）: ")
	var key string
	fmt.Scanln(&key)
	if key == "" {
		return
	}
	result := verify(key)
	texts := map[int]string{
		1: "通过", 0: "未激活", -1: "机器不匹配", -2: "签名无效",
		-3: "已过期", -4: "重放检测", -5: "状态文件异常", -100: "其他错误",
	}
	fmt.Printf("验证结果: %d (%s)\n", result, texts[result])
}
