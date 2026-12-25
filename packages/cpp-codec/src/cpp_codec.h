#ifndef EXAMPLE_CPP_CODEC_H
#define EXAMPLE_CPP_CODEC_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

uint32_t example_cpp_codec_crc32(const uint8_t* data, size_t len);

#ifdef __cplusplus
}
#endif

#endif
