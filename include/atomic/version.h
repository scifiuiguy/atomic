#pragma once

#ifdef __cplusplus
extern "C" {
#endif

/** Returns the Atomic release version string (NUL-terminated, static storage). */
const char* atomic_version(void);

#ifdef __cplusplus
}
#endif