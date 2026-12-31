cmake_minimum_required(VERSION 3.16)
project(custom_streambuf_cross_tu LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 20)
add_executable(app main.cpp upper.cpp)
