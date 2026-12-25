#include <cstdint>
#include <limits>

#include "cpp_consumer.h"

int main() {
    int32_t out = 0;
    if (example_cpp_consumer::checked_add(20, 22, &out) != 0 || out != 42) {
        return 1;
    }
    const int32_t max_val = std::numeric_limits<int32_t>::max();
    if (example_cpp_consumer::checked_add(max_val, 1, &out) != -2) {
        return 1;
    }
    if (example_cpp_consumer::checked_add(1, 2, nullptr) != -1) {
        return 1;
    }
    return 0;
}
