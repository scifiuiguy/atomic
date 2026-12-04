#include <atomic/version.h>

#include <cstring>
#include <iostream>

int main() {
  const char* v = atomic_version();
  if (v == nullptr || std::strlen(v) == 0) {
    std::cerr << "atomic_version() returned empty\n";
    return 1;
  }
  std::cout << v << '\n';
  return 0;
}