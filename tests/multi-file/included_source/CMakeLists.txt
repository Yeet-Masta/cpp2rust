cmake_minimum_required(VERSION 3.16)
project(included_source LANGUAGES C)
add_executable(app first_a.c main.c second_a.c squares.c)
