from launch import LaunchDescription
from launch_ros.actions import Node

def generate_launch_description():
    return LaunchDescription([
        Node(
            package='sim_pkg',
            executable='simulator',
            output='screen',
            emulate_tty=True
        ),
        Node(
            package='genetic_pkg',
            executable='genetic_node',
            output='screen',
            emulate_tty=True
        )
    ])