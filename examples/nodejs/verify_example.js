// 激活码验证示例 (Node.js)
// 运行前请将 license_verify.dll 放到本目录。
// 依赖: npm install koffi
const koffi = require('koffi');
const path = require('path');
const readline = require('readline');

const libPath = path.join(__dirname, 'license_verify.dll');
const lib = koffi.load(libPath);

// 声明 C ABI
// 生成紧凑机器码（board_hash:disk_hash），供提交给管理员签发，可直接作为母端 license-master issue --mid 参数
const GenerateMachineCodeEx = lib.func('int GenerateMachineCodeEx(char* outBuffer, int bufferSize)');
const VerifyLicense = lib.func('int VerifyLicense(const char* licenseKey, const char* machineCode)');
const GetLastErrorMsg = lib.func('int GetLastErrorMsg(char* outBuffer, int bufferSize)');

function getError() {
  const buf = Buffer.alloc(512);
  GetLastErrorMsg(buf, 512);
  return buf.readCString(0) || '';
}

function getMachineCode() {
  const buf = Buffer.alloc(256);
  const n = GenerateMachineCodeEx(buf, 256);
  if (n < 0) throw new Error('生成机器码失败: ' + getError());
  return buf.readCString(0);
}

async function main() {
  console.log('=== 激活码验证示例 (Node.js) ===');
  try {
    const code = getMachineCode();
    console.log('本机机器码:', code);
    console.log('请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。');
  } catch (e) { console.log(e.message); return; }

  const rl = readline.createInterface({ input: process.stdin, output: process.stdout });
  rl.question('请输入激活码（回车跳过）: ', (key) => {
    key = key.trim();
    if (key) {
      const result = VerifyLicense(key, null);
      const texts = { 1: '通过', 0: '未激活', '-1': '机器不匹配', '-2': '签名无效',
        '-3': '已过期', '-4': '重放检测', '-5': '状态文件异常', '-100': '其他错误' };
      console.log(`验证结果: ${result} (${texts[result] || '未知'})`);
      if (result !== 1) console.log('错误详情:', getError());
    }
    rl.close();
  });
}

main();
