#include <cstddef>
#include <cstdint>

#include "cpp_codec.h"

int main() {
    if (example_cpp_codec_crc32(nullptr, 0U) != 0U) {
        return 1;
    }
    constexpr uint8_t kSample[] = {
        '1', '2', '3', '4', '5', '6', '7', '8', '9',
    };
    if (example_cpp_codec_crc32(kSample, 0U) != 0U) {
        return 1;
    }
    if (example_cpp_codec_crc32(kSample, sizeof(kSample)) != 0xCBF43926U) {
        return 1;
    }
    return 0;
}
