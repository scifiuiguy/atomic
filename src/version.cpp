#include <atomic/version.h>

#ifndef ATOMIC_VERSION_STRING
#define ATOMIC_VERSION_STRING "0.0.1"
#endif

const char* atomic_version(void) { return ATOMIC_VERSION_STRING; }