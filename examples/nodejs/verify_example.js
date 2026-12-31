// 激活码验证示例 (Node.js)
// 运行前请将 license_verify.dll (Windows) / liblicense_verify.so (Linux) / liblicense_verify.dylib (macOS)
// 放到本目录。
// 依赖: npm install koffi（第三方库 koffi 采用 MPL-2.0 许可，本示例仅调用其公开 FFI API）
const koffi = require('koffi');
const path = require('path');
const readline = require('readline');

const libName =
  process.platform === 'win32'
    ? 'license_verify.dll'
    : process.platform === 'darwin'
      ? 'liblicense_verify.dylib'
      : 'liblicense_verify.so';
const libPath = path.join(__dirname, libName);
const lib = koffi.load(libPath);

// 声明 C ABI
// 生成紧凑机器码（board_hash:disk_hash），供提交给管理员签发，可直接作为母端 license-master issue --mid 参数
const GenerateMachineCodeEx = lib.func('int GenerateMachineCodeEx(uint8_t* outBuffer, int bufferSize)');
const VerifyLicense = lib.func('int VerifyLicense(const char* licenseKey, const char* machineCode)');
const ActivateLicense = lib.func('int ActivateLicense(const char* licenseKey, const char* machineCode)');
const VerifyLicenseFile = lib.func('int VerifyLicenseFile(const char* filePath)');
const GetLastErrorMsg = lib.func('int GetLastErrorMsg(uint8_t* outBuffer, int bufferSize)');

function readCString(buf) {
  const nul = buf.indexOf(0);
  return buf.toString('utf8', 0, nul >= 0 ? nul : buf.length);
}

function getError() {
  const buf = Buffer.alloc(512);
  const n = GetLastErrorMsg(buf, buf.length);
  return n > 0 ? readCString(buf) : '';
}

function getMachineCode() {
  const buf = Buffer.alloc(256);
  const n = GenerateMachineCodeEx(buf, buf.length);
  if (n < 0) throw new Error('生成机器码失败: ' + getError());
  return readCString(buf);
}

function reportResult(result) {
  const texts = {
    1: '通过',
    0: '未激活',
    '-1': '机器不匹配',
    '-2': '签名无效',
    '-3': '已过期',
    '-4': '重放检测',
    '-5': '状态文件异常',
    '-100': '其他错误',
  };
  console.log(`验证结果: ${result} (${texts[result] || '未知'})`);
  if (result !== 1) {
    console.log('错误详情:', getError());
  }
}

async function main() {
  let code;
  try {
    code = getMachineCode();
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }

  const arg = process.argv[2];
  if (arg === '--machine-code') {
    console.log(code);
    return;
  }

  console.log('=== 激活码验证示例 (Node.js) ===');
  console.log('本机机器码:', code);
  console.log('请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。');

  if (arg !== undefined) {
    const result = VerifyLicense(arg.trim(), null);
    reportResult(result);
    if (result !== 1) process.exit(2);
    return;
  }

  const rl = readline.createInterface({ input: process.stdin, output: process.stdout });
  rl.question('请输入激活码（回车跳过）: ', (key) => {
    key = key.trim();
    if (key) {
      reportResult(VerifyLicense(key, null));
    }
    rl.close();
  });
}

module.exports = { getMachineCode, getError, VerifyLicense, ActivateLicense, VerifyLicenseFile };

if (require.main === module) {
  main();
}
