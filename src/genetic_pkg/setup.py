from setuptools import find_packages, setup
from glob import glob

package_name = 'genetic_pkg'

setup(
    name=package_name,
    version='0.0.0',
    packages=find_packages(exclude=['test']),
    data_files=[
        ('share/ament_index/resource_index/packages',
            ['resource/' + package_name]),
        ('share/' + package_name, ['package.xml']),
        ('share/{}'.format(package_name), glob('launch/*.launch.py')),
    ],
    install_requires=['setuptools'],
    zip_safe=True,
    maintainer='upm',
    maintainer_email='upm@todo.todo',
    description='Paquete ROS2 algoritmo genetico PID',
    license='TODO: License declaration',
    tests_require=['pytest'],
    entry_points={
        'console_scripts': [
            'genetic_node = genetic_pkg.genetic:main'
        ],
    },
)