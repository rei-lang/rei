sus printf(fmt: *char, ...): i32;

fuck main(argc: i32, argv: **char): i32 {
    i: i32 = 1;
    while i<argc {
        if i>1 printf(" ");
        printf("%s", argv[i++]);
    }
}
