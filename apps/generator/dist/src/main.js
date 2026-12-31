// 激活码生成器前端逻辑
// 通过 Tauri invoke 调用 Rust 后端命令

const tauriGlobal = window.__TAURI__ || {};
const invoke = tauriGlobal.core ? tauriGlobal.core.invoke : async () => { throw new Error('Tauri runtime unavailable'); };
const { open: openDialog, save: saveDialog } = tauriGlobal.dialog || {};
const { writeTextFile } = tauriGlobal.fs || {};
// Tauri v2 clipboard-manager 插件挂载在 window.__TAURI__.clipboardManager
const clipboard =
  tauriGlobal.clipboardManager ||
  tauriGlobal.clipboard ||
  { writeText: async (t) => navigator.clipboard.writeText(t) };

// 当前已加载的密钥信息（前端缓存，私钥不离开后端）
let currentKey = null; // { kid, publicKeyHex }

/* ========== 通用 UI ========== */

function showInfo(text, isError = false) {
  const bar = document.getElementById('info-bar');
  const icon = document.getElementById('info-icon');
  document.getElementById('info-text').textContent = text;
  bar.hidden = false;
  icon.textContent = isError ? '\uE783' : '\uE73E';
  icon.style.color = isError ? 'var(--error)' : 'var(--accent)';
  clearTimeout(showInfo._t);
  showInfo._t = setTimeout(() => (bar.hidden = true), 3500);
}

function showResult(elId, text, type) {
  const el = document.getElementById(elId);
  el.textContent = text;
  el.className = 'result-banner ' + type;
  el.hidden = false;
}

async function copyText(text) {
  try {
    await clipboard.writeText(text);
    showInfo('已复制到剪贴板');
  } catch (e) {
    showInfo('复制失败: ' + e, true);
  }
}

/* ========== 导航 ========== */

document.querySelectorAll('.nav-item[data-page]').forEach((btn) => {
  btn.addEventListener('click', () => {
    document.querySelectorAll('.nav-item[data-page]').forEach((b) => b.classList.remove('active'));
    btn.classList.add('active');
    const page = btn.dataset.page;
    document.querySelectorAll('.page').forEach((p) => {
      const isTarget = p.id === 'page-' + page;
      // 同步切换 class 与 hidden 属性，避免 HTML [hidden] 默认样式遮蔽激活标签页
      p.classList.toggle('active', isTarget);
      p.hidden = !isTarget;
    });
  });
});

/* ========== 主题切换 ========== */

function applyTheme(dark) {
  document.body.className = dark ? 'theme-dark' : 'theme-light';
  document.getElementById('theme-icon').textContent = dark ? '\uE793' : '\uE706';
  document.getElementById('theme-label').textContent = dark ? '浅色模式' : '深色模式';
  applyTheme._dark = dark;
}
document.getElementById('toggle-theme').addEventListener('click', () => applyTheme(!applyTheme._dark));
applyTheme(false);

/* ========== 窗口控制 ========== */

document.getElementById('btn-min').addEventListener('click', async () => {
  await tauriGlobal.window.getCurrentWindow().minimize();
});
document.getElementById('btn-close').addEventListener('click', async () => {
  await tauriGlobal.window.getCurrentWindow().close();
});

/* ========== 密钥管理：生成 ========== */

document.getElementById('btn-generate').addEventListener('click', async () => {
  const kid = document.getElementById('gen-kid').value.trim();
  const pass = document.getElementById('gen-pass').value;
  if (!kid) return showInfo('请填写密钥标识 kid', true);
  if (/[=;\s]/.test(kid)) return showInfo('kid 不能包含空格、"=" 或 ";"', true);
  if (pass.length < 8) return showInfo('口令至少 8 位', true);

  try {
    const savePath = await saveDialog({
      defaultPath: `${kid}.lickey`,
      filters: [{ name: 'License Key', extensions: ['lickey'] }],
    });
    if (!savePath) return;

    const result = await invoke('generate_and_save_keypair', { kid, password: pass, path: savePath });
    currentKey = { kid: result.kid, publicKeyHex: result.public_key_hex };
    document.getElementById('gen-pass').value = '';
    updateKeyStatus();
    showInfo(`密钥对已生成，私钥文件已保存到 ${savePath}`);
  } catch (e) {
    showInfo('生成失败: ' + e, true);
  }
});

/* ========== 密钥管理：导入 ========== */

document.getElementById('btn-pick-keyfile').addEventListener('click', async () => {
  const selected = await openDialog({
    filters: [{ name: 'License Key', extensions: ['lickey'] }],
    multiple: false,
  });
  if (selected) document.getElementById('imp-path').value = selected;
});

document.getElementById('btn-import').addEventListener('click', async () => {
  const path = document.getElementById('imp-path').value.trim();
  const pass = document.getElementById('imp-pass').value;
  if (!path) return showInfo('请选择私钥文件', true);
  if (!pass) return showInfo('请输入口令', true);

  try {
    const result = await invoke('load_keypair', { path, password: pass });
    currentKey = { kid: result.kid, publicKeyHex: result.public_key_hex };
    document.getElementById('imp-pass').value = '';
    updateKeyStatus();
    showInfo(`已导入密钥 ${result.kid}`);
  } catch (e) {
    showInfo('导入失败（口令错误或文件损坏）: ' + e, true);
  }
});

function updateKeyStatus() {
  const card = document.getElementById('key-status-card');
  if (!currentKey) { card.hidden = true; return; }
  card.hidden = false;
  document.getElementById('cur-kid').textContent = currentKey.kid;
  document.getElementById('cur-pubkey').textContent = currentKey.publicKeyHex;
}

document.getElementById('btn-copy-pubkey').addEventListener('click', () => {
  if (currentKey) copyText(currentKey.publicKeyHex);
});

const btnCopyEmbed = document.getElementById('btn-copy-embed');
if (btnCopyEmbed) {
  btnCopyEmbed.addEventListener('click', () => {
    if (currentKey) copyText(`${currentKey.kid}=${currentKey.publicKeyHex}`);
  });
}

/* ========== 签发激活码 ========== */

// 默认将日期选择器的最小可选日期设为今天
(function initMinDate() {
  const expInput = document.getElementById('issue-exp');
  if (!expInput) return;
  const now = new Date();
  const yyyy = now.getFullYear();
  const mm = String(now.getMonth() + 1).padStart(2, '0');
  const dd = String(now.getDate()).padStart(2, '0');
  expInput.min = `${yyyy}-${mm}-${dd}`;
})();

document.getElementById('btn-issue').addEventListener('click', async () => {
  if (!currentKey) return showInfo('请先生成或导入密钥', true);
  const app = document.getElementById('issue-app').value.trim();
  const mid = document.getElementById('issue-mid').value.trim();
  const never = document.getElementById('issue-never').checked;
  const expDate = document.getElementById('issue-exp').value;

  if (!app) return showInfo('请填写应用标识', true);
  if (!mid) return showInfo('请填写机器硬件码', true);
  if (!never && !expDate) return showInfo('请选择过期日期或勾选永不过期', true);

  const exp = never ? 0 : Math.floor(new Date(expDate + 'T23:59:59').getTime() / 1000);
  if (!never && (Number.isNaN(exp) || exp * 1000 < Date.now())) {
    return showInfo('过期日期不能早于当前时间', true);
  }

  try {
    const license = await invoke('issue_license', {
      app,
      hardwareCode: mid,
      exp,
    });
    document.getElementById('issue-result').value = license;
    document.getElementById('issue-result-card').hidden = false;
    showInfo('激活码已签发');
  } catch (e) {
    showInfo('签发失败: ' + e, true);
  }
});

document.getElementById('issue-never').addEventListener('change', (e) => {
  document.getElementById('issue-exp').disabled = e.target.checked;
});

document.getElementById('btn-copy-license').addEventListener('click', () => {
  const v = document.getElementById('issue-result').value;
  if (v) copyText(v);
});

document.getElementById('btn-save-license').addEventListener('click', async () => {
  const v = document.getElementById('issue-result').value;
  if (!v) return;
  const path = await saveDialog({
    defaultPath: 'license.key',
    filters: [{ name: 'License', extensions: ['key', 'lic'] }],
  });
  if (!path) return;
  try {
    await writeTextFile(path, v);
    showInfo('已保存到 ' + path);
  } catch (e) {
    showInfo('保存失败: ' + e, true);
  }
});

/* ========== 验证测试 ========== */

document.getElementById('btn-gen-mcode').addEventListener('click', async () => {
  try {
    const code = await invoke('generate_machine_code');
    document.getElementById('local-machine-code').textContent = code;
  } catch (e) {
    showInfo('生成机器码失败: ' + e, true);
  }
});

document.getElementById('btn-copy-mcode').addEventListener('click', () => {
  const t = document.getElementById('local-machine-code').textContent;
  if (t && !t.startsWith('点击')) copyText(t);
});

document.getElementById('btn-verify').addEventListener('click', async () => {
  const input = document.getElementById('verify-input').value.trim();
  if (!input) return showInfo('请输入激活码', true);
  try {
    const result = await invoke('test_verify', { licenseKey: input });
    if (result.ok) {
      showResult('verify-result', `验证通过 — app: ${result.app}`, 'success');
    } else {
      showResult('verify-result', `验证失败 — ${result.message} (code ${result.code})`, 'error');
    }
  } catch (e) {
    showResult('verify-result', '验证异常: ' + e, 'error');
  }
});
