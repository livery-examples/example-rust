#include <array>
#include <cstdint>

#include "cpp_codec.h"

int main() {
    if (example_cpp_codec_crc32(nullptr, 0U) != 0U) {
        return 1;
    }
    constexpr std::array<uint8_t, 9> kSample = {
        '1', '2', '3', '4', '5', '6', '7', '8', '9',
    };
    if (example_cpp_codec_crc32(kSample.data(), 0U) != 0U) {
        return 1;
    }
    if (example_cpp_codec_crc32(kSample.data(), kSample.size()) != 0xCBF43926U) {
        return 1;
    }
    return 0;
}
