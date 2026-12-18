-- Sends one Atomic editor pinch when LÖVR sees a right-hand pinch start.
-- The editor speaks one JSON line per TCP connection: {"op":"pinch"}
-- on 127.0.0.1:9876. The same message the Quest trigger scene sends.

local EditorPinch = {}

local HOST_BYTES = { 127, 0, 0, 1 }
local PORT = 9876
local TIMEOUT_US = 250000

local ffi = require('ffi')
local ws2 = ffi.load('ws2_32')

ffi.cdef[[
typedef uint16_t WORD;
typedef uintptr_t SOCKET;
typedef struct {
  WORD wVersion;
  WORD wHighVersion;
  unsigned short iMaxSockets;
  unsigned short iMaxUdpDg;
  char *lpVendorInfo;
  char szDescription[257];
  char szSystemStatus[129];
} WSADATA;
typedef struct {
  int16_t sin_family;
  uint16_t sin_port;
  uint8_t sin_addr[4];
  char sin_zero[8];
} sockaddr_in;
typedef struct {
  unsigned int fd_count;
  SOCKET fd_array[64];
} fd_set;
typedef struct {
  long tv_sec;
  long tv_usec;
} timeval;
int WSAStartup(WORD version, WSADATA *data);
SOCKET socket(int af, int type, int protocol);
int connect(SOCKET s, const void *name, int namelen);
int send(SOCKET s, const char *buf, int len, int flags);
int recv(SOCKET s, char *buf, int len, int flags);
int closesocket(SOCKET s);
int setsockopt(SOCKET s, int level, int optname, const char *optval, int optlen);
int getsockopt(SOCKET s, int level, int optname, char *optval, int *optlen);
int ioctlsocket(SOCKET s, long cmd, unsigned long *argp);
int select(int nfds, fd_set *rd, fd_set *wr, fd_set *ex, timeval *tv);
int WSAGetLastError(void);
]]

local INVALID = ffi.cast('SOCKET', -1)
local started = false

local function htons(port)
  local hi = math.floor(port / 256)
  local lo = port % 256
  return lo * 256 + hi
end

local function ensure_wsa()
  if started then
    return true
  end
  local data = ffi.new('WSADATA')
  if ws2.WSAStartup(0x0202, data) ~= 0 then
    return false, 'WSAStartup failed'
  end
  started = true
  return true
end

local function fd_with(sock)
  local set = ffi.new('fd_set')
  set.fd_count = 1
  set.fd_array[0] = sock
  return set
end

local function wait_writable(sock)
  local write_set = fd_with(sock)
  local tv = ffi.new('timeval')
  tv.tv_usec = TIMEOUT_US
  local ready = ws2.select(0, nil, write_set, nil, tv)
  if ready <= 0 then
    return false, 'editor control socket timed out'
  end
  local err = ffi.new('int[1]')
  local len = ffi.new('int[1]', ffi.sizeof('int'))
  ws2.getsockopt(sock, 0xffff, 0x1007, ffi.cast('char*', err), len)
  if err[0] ~= 0 then
    return false, 'connect error ' .. tostring(err[0])
  end
  return true
end

function EditorPinch.send()
  local ok, err = ensure_wsa()
  if not ok then
    print('Atomic editor pinch failed:', err)
    return
  end

  local sock = ws2.socket(2, 1, 6)
  if sock == INVALID then
    print('Atomic editor pinch failed: socket', ws2.WSAGetLastError())
    return
  end

  local function finish(message)
    ws2.closesocket(sock)
    if message then
      print('Atomic editor pinch failed:', message)
    end
  end

  local nb = ffi.new('unsigned long[1]', 1)
  ws2.ioctlsocket(sock, ffi.cast('long', 0x8004667E), nb)

  local addr = ffi.new('sockaddr_in')
  addr.sin_family = 2
  addr.sin_port = htons(PORT)
  for i = 1, 4 do
    addr.sin_addr[i - 1] = HOST_BYTES[i]
  end

  local connected = ws2.connect(sock, addr, ffi.sizeof(addr))
  if connected ~= 0 and ws2.WSAGetLastError() ~= 10035 then
    finish('connect ' .. tostring(ws2.WSAGetLastError()))
    return
  end
  if connected ~= 0 then
    local ready, wait_err = wait_writable(sock)
    if not ready then
      finish(wait_err)
      return
    end
  end

  local payload = '{"op":"pinch"}\n'
  local sent = ws2.send(sock, payload, #payload, 0)
  if sent ~= #payload then
    finish('send ' .. tostring(ws2.WSAGetLastError()))
    return
  end

  local read_set = fd_with(sock)
  local tv = ffi.new('timeval')
  tv.tv_usec = TIMEOUT_US
  if ws2.select(0, read_set, nil, nil, tv) > 0 then
    local buf = ffi.new('char[256]')
    local n = ws2.recv(sock, buf, 255, 0)
    if n > 0 then
      print('Atomic editor pinch:', ffi.string(buf, n))
    end
  else
    print('Atomic editor pinch sent')
  end
  ws2.closesocket(sock)
end

return EditorPinch
