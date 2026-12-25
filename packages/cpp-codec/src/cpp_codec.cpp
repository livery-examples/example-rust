#include "cpp_codec.h"

namespace {
constexpr uint32_t kCrcInit = 0xFFFFFFFFU;
constexpr uint32_t kCrcPoly = 0xEDB88320U;
constexpr int kBitsPerByte = 8;
} // namespace

uint32_t example_cpp_codec_crc32(const uint8_t* data, size_t len) {
    if (data == nullptr || len == 0U) {
        return 0U;
    }
    uint32_t crc = kCrcInit;
    for (size_t i = 0U; i < len; ++i) {
        crc ^= static_cast<uint32_t>(data[i]);
        for (int bit = 0; bit < kBitsPerByte; ++bit) {
            const uint32_t mask = (crc & 1U) != 0U ? kCrcPoly : 0U;
            crc = (crc >> 1U) ^ mask;
        }
    }
    return ~crc;
}
