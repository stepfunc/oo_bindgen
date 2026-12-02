void version_tests(void);
void constant_tests(void);
void enum_tests(void);
void error_tests(void);
void duration_tests(void);
void primitive_iterator_tests(void);
void string_tests(void);
void structure_tests(void);
void callback_tests(void);
void iterator_tests(void);
void universal_tests(void);

int main(void)
{
    version_tests();
    constant_tests();
    enum_tests();
    error_tests();
    duration_tests();
    primitive_iterator_tests();
    string_tests();
    structure_tests();
    callback_tests();
    iterator_tests();
    universal_tests();

    return 0;
}
