program VerifyExample;

{$APPTYPE CONSOLE}
{$R+}

uses
  System.SysUtils, System.AnsiStrings;

// 声明 C ABI 函数（license_verify.dll）
// GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），
// 供提交给管理员签发，可直接作为母端 license-master issue --mid 参数。
function GenerateMachineCodeEx(outBuffer: PAnsiChar; bufferSize: Integer): Integer; cdecl;
  external 'license_verify.dll';
function VerifyLicense(licenseKey: PAnsiChar; machineCode: PAnsiChar): Integer; cdecl;
  external 'license_verify.dll';
function GetLastErrorMsg(outBuffer: PAnsiChar; bufferSize: Integer): Integer; cdecl;
  external 'license_verify.dll';

function GetError: string;
var
  Buf: array[0..511] of AnsiChar;
begin
  GetLastErrorMsg(Buf, SizeOf(Buf));
  Result := string(Buf);
end;

function ResultText(Code: Integer): string;
begin
  case Code of
    1: Result := '通过';
    0: Result := '未激活';
    -1: Result := '机器不匹配';
    -2: Result := '签名不匹配';
    -3: Result := '已过期';
    -4: Result := '重放检测';
    -5: Result := '状态文件异常';
  else
    Result := '其他错误';
  end;
end;

var
  Buf: array[0..255] of AnsiChar;
  N: Integer;
  Key: AnsiString;
begin
  Writeln('=== 激活码验证示例 (Delphi) ===');
  N := GenerateMachineCodeEx(Buf, SizeOf(Buf));
  if N < 0 then
  begin
    Writeln('生成机器码失败: ', GetError);
    Exit;
  end;
  Writeln('本机机器码: ', string(Buf));
  Writeln('请将机器码提交给管理员获取激活码（紧凑格式，可直接作为母端 license-master issue --mid 参数）。');

  Write('请输入激活码（回车跳过）: ');
  Readln(Key);
  if Key = '' then Exit;

  N := VerifyLicense(PAnsiChar(Key), nil);
  Writeln(Format('验证结果: %d (%s)', [N, ResultText(N)]));
  if N <> 1 then
    Writeln('错误详情: ', GetError);
end.
