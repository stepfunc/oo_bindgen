#include <cstring>

void version_tests();
void version_mismatch_tests();
void constant_tests();
void defaulted_interface_tests();
void enum_tests();
void error_tests();
void duration_tests();
void string_tests();
void structure_tests();
void callback_tests();
void callback_failure_tests();
void iterator_tests();
void primitive_iterator_tests();
void universal_tests();
void collection_tests();
void thread_tests();

int main(int argc, char* argv[])
{
    if (argc > 1 && std::strcmp(argv[1], "version-mismatch") == 0) {
        version_mismatch_tests();
        return 0;
    }

    version_tests();
    constant_tests();
    defaulted_interface_tests();
    enum_tests();
    error_tests();
    iterator_tests();
    primitive_iterator_tests();
    duration_tests();
    string_tests();
    structure_tests();
    callback_tests();
    callback_failure_tests();
    universal_tests();
    collection_tests();
    thread_tests();

    return 0;
}