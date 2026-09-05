#ifndef LICENSE_VERIFY_H
#define LICENSE_VERIFY_H

#ifdef __cplusplus
extern "C" {
#endif

/* 生成当前机器的机器码（供用户提交）。
 * outBuffer: 输出缓冲区  |  bufferSize: 缓冲区大小（含 '\0'）
 * 返回: 实际写入长度（含 '\0'），失败返回 -1。
 */
int GenerateMachineCode(char* outBuffer, int bufferSize);

/* 生成当前机器的紧凑机器码（board_hash:disk_hash，供母端签发）。
 * 客户端应优先使用本函数，输出可直接作为母端 `issue --mid` 参数。
 * 返回: 实际写入长度（含 '\0'），失败返回 -1。
 */
int GenerateMachineCodeEx(char* outBuffer, int bufferSize);

/* 验证激活码是否有效（幂等：同一激活码可重复验证，适用于每次启动验证）。
 * licenseKey: 激活码字符串（单行 Base64）；为空/空白按「未激活」处理
 * machineCode: 当前机器码，可为 NULL（库内部采集）；非空须为紧凑格式
 *              board_hash:disk_hash（GenerateMachineCodeEx 的输出）
 * 返回: 1=通过, 0=未激活（未提供激活码）, -1=机器不匹配, -2=签名无效,
 *       -3=已过期, -5=状态文件异常, -100=其他错误
 */
int VerifyLicense(const char* licenseKey, const char* machineCode);

/* 一次性激活：验证通过后将 nonce 写入本地池，重复激活返回 -4（重放）。
 * 适用于「激活一次后由宿主自行记录激活状态」的集成方式；
 * 常规「每次启动验证」请使用 VerifyLicense。
 * 返回: 1=通过, 0=未激活, -1=机器不匹配, -2=签名无效,
 *       -3=已过期, -4=重放检测, -5=状态文件异常, -100=其他错误
 */
int ActivateLicense(const char* licenseKey, const char* machineCode);

/* 从文件加载并验证激活码。
 * filePath: 激活码文件路径（文件内容为单行 Base64 字符串）
 * 文件不存在或内容为空按「未激活」处理（返回 0）。
 * 返回值同 VerifyLicense。
 */
int VerifyLicenseFile(const char* filePath);

/* 获取最近一次错误的详细描述（线程本地）。
 * outBuffer: 输出缓冲区  |  bufferSize: 缓冲区大小
 * 返回: 实际写入长度（含 '\0'），无错误返回 0。
 */
int GetLastErrorMsg(char* outBuffer, int bufferSize);

#ifdef __cplusplus
}
#endif

#endif /* LICENSE_VERIFY_H */
