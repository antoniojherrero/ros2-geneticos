# generated from rosidl_cmake/cmake/rosidl_cmake_aggregate_target-extras.cmake.in

# Create a convenience aggregate target msgs_control::msgs_control
# that links all generated interface targets, so downstream packages can use
# a single modern CMake target name instead of ${msgs_control_TARGETS}.
if(msgs_control_TARGETS AND NOT TARGET msgs_control::msgs_control)
  add_library(msgs_control::msgs_control INTERFACE IMPORTED)
  set_target_properties(msgs_control::msgs_control PROPERTIES
    INTERFACE_LINK_LIBRARIES "${msgs_control_TARGETS}")
endif()
