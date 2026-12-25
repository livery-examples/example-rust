#include "cpp_consumer.h"

#include "example_ffi_rs.h"

namespace example_cpp_consumer {

int32_t checked_add(int32_t lhs, int32_t rhs, int32_t* out) {
    return example_ffi_rs_checked_add(lhs, rhs, out);
}

} // namespace example_cpp_consumer
