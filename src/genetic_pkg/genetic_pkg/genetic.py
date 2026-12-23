import random
from operator import itemgetter
from matplotlib import pyplot as plt

import rclpy
from rclpy.node import Node
from rclpy.logging import LoggingSeverity
from msgs_control.srv import SimPID

# Importamos Controller y Performance de sim_pkg para poder dibujar el resultado final
from sim_pkg.utils.Controller import Controller
from sim_pkg.utils.Performance import Performance

from std_msgs.msg import Float32
from geometry_msgs.msg import Vector3

# Algoritmo genetico integrado como nodo de ROS 2
class Genetico(Node):

    def __init__(self):
        super().__init__('genetic_node')

        # Nivel de log: INFO por defecto. Con -p debug:=true pasa a DEBUG.
        self.declare_parameter('debug', False)
        if self.get_parameter('debug').value:
            self.get_logger().set_level(LoggingSeverity.DEBUG)
            self.get_logger().debug('Modo depuraci\u00f3n activado (nivel DEBUG)')
        else:
            self.get_logger().set_level(LoggingSeverity.INFO)

        # Cliente del servicio /serv/sim_pid
        self.cli = self.create_client(SimPID, '/serv/sim_pid')
        while not self.cli.wait_for_service(timeout_sec=1.0):
            self.get_logger().warning('Esperando al servicio /serv/sim_pid...')

        self.fitness_pub = self.create_publisher(Float32, '/genetic/best_fitness', 10)
        self.gains_pub = self.create_publisher(Vector3, '/genetic/best_gains', 10)

        # Fitness
        self.Fitness = 0
        self.w = (25., .6, 200., 15.)  # weight of ts, d, overshoot, ess
        self.get_logger().info('Nodo genetic_node inicializado correctamente')

    def llamada_control(self, Gen_Kp, Gen_Ki, Gen_Kd):
        # Preparar peticion al servicio /serv/sim_pid
        request = SimPID.Request()
        request.kp = float(Gen_Kp)
        request.ki = float(Gen_Ki)
        request.kd = float(Gen_Kd)

        # Llamada sincrona (esperando respuesta del servicio)
        future = self.cli.call_async(request)
        rclpy.spin_until_future_complete(self, future)
        response = future.result()

        if response is None:
            self.get_logger().error(
                f'Error: sin respuesta de /serv/sim_pid para Kp={Gen_Kp:.4f}, Ki={Gen_Ki:.4f}, Kd={Gen_Kd:.4f}'
            )
            return float('inf')

        overshoot = abs(response.overshoot)
        d = abs(response.d)
        Ess = abs(response.ess)
        Ts = abs(response.ts)

        Fitness = (1/5)*(
            self.w[0] * Ts +
            self.w[1] * d +
            self.w[2] * overshoot +
            self.w[3] * Ess
        )

        # Log de depuracion por cada individuo evaluado (oculto en modo produccion)
        self.get_logger().debug(
            f'Eval Kp={Gen_Kp:.4f}, Ki={Gen_Ki:.4f}, Kd={Gen_Kd:.4f} -> '
            f'Ts={Ts:.4f}, d={d:.4f}, O={overshoot:.4f}, Ess={Ess:.4f} | Fitness={Fitness:.4f}'
        )

        return Fitness

    # Funcion de evaluacion (fitness)
    def evaluate(self, chromosome):
        fitness = self.llamada_control(chromosome[0], chromosome[1], chromosome[2])
        return fitness

    # Generar un cromosoma aleatorio
    def generate_random_chromosome(self, length):
        chromosome = []
        for _ in range(length):
            gene = random.uniform(0.0, 10.0)  # Generar numero aleatorio en el rango [0.0, 10.0]
            chromosome.append(gene)
        return chromosome

    # Cruzar dos cromosomas
    def crossover(self, chromosome1, chromosome2, crossover_rate):
        new_chromosome = chromosome1
        if random.random() < crossover_rate:
            crossover_point = random.randint(1, len(chromosome1) - 1)
            new_chromosome = chromosome1[:crossover_point] + chromosome2[crossover_point:]
        return new_chromosome

    # Mutar un cromosoma
    def mutate(self, chromosome, mutation_rate):
        mutated_chromosome = []
        for gene in chromosome:
            if random.random() < mutation_rate:
                mutated_gene = random.uniform(0.0, 10.0)  # Generar numero aleatorio en el rango [0.0, 10.0]
            else:
                mutated_gene = gene
            mutated_chromosome.append(mutated_gene)
        return mutated_chromosome

    # Seleccion por torneo
    def selection_tournament(self, population_size, evaluated_population, T):
        parents = []
        while len(parents) < population_size:
            candidates = []
            for ite in range(T):
                candidates.append(random.choice(evaluated_population))
            parents.append(min(candidates, key=itemgetter(1))[0])
        return parents

    # Algoritmo genetico
    def genetic_algorithm(self, population_size, chromosome_length, generations, mutation_rate, crossover_rate):
        self.get_logger().info(
            f'Iniciando algoritmo genetico: pob={population_size}, gen={generations}, '
            f'mut={mutation_rate}, cross={crossover_rate}'
        )

        population = []
        for _ in range(population_size):
            chromosome = self.generate_random_chromosome(chromosome_length)
            population.append(chromosome)

        for generation in range(generations):
            # Evaluacion de la poblacion
            evaluated_population = [(chromosome, self.evaluate(chromosome)) for chromosome in population]

            best_gen = min(evaluated_population, key=lambda x: x[1])
            msg_fitness = Float32()
            msg_fitness.data = float(best_gen[1])
            self.fitness_pub.publish(msg_fitness)

            msg_gains = Vector3()
            msg_gains.x = float(best_gen[0][0])
            msg_gains.y = float(best_gen[0][1])
            msg_gains.z = float(best_gen[0][2])
            self.gains_pub.publish(msg_gains)
            self.get_logger().info(
                f'Generacion {generation + 1}/{generations} | '
                f'Fitness: {best_gen[1]:.4f} | '
                f'Kp={best_gen[0][0]:.4f}, Ki={best_gen[0][1]:.4f}, Kd={best_gen[0][2]:.4f}'
            )

            # Seleccion de padres mediante torneo de longitud T
            parents = []
            T = 5  # Se seleccionan 5 cromosomas de manera aleatoria para el torneo. Nos quedaremos con el de menor funcion de fitness
            parents = self.selection_tournament(population_size, evaluated_population, T)

            # Cruzamiento y mutacion para generar descendencia
            offspring = []
            for i in range(0, population_size, 2):
                parent1 = parents[i]
                parent2 = parents[i + 1]
                child1 = self.crossover(parent1, parent2, crossover_rate)
                child2 = self.crossover(parent2, parent1, crossover_rate)
                mutated_child1 = self.mutate(child1, mutation_rate)
                mutated_child2 = self.mutate(child2, mutation_rate)
                offspring.extend([mutated_child1, mutated_child2])

            # Elitismo: conservar siempre el mejor cromosoma de la generacion
            offspring[0] = list(best_gen[0])
            # Reemplazar la poblacion anterior con la descendencia
            population = offspring

        # Devolver el mejor cromosoma de la ultima generacion
        best_chromosome = min(evaluated_population, key=lambda x: x[1])
        self.get_logger().info(
            f'Optimizacion finalizada | Mejor fitness={best_chromosome[1]:.4f} | '
            f'Kp={best_chromosome[0][0]:.4f}, Ki={best_chromosome[0][1]:.4f}, Kd={best_chromosome[0][2]:.4f}'
        )
        return best_chromosome


class dibujacontrol:

    def dibujar(self, Kp, Ki, Kd):
        fig, ax = plt.subplots()
        fig, ax2 = plt.subplots()
        P = Performance()

        controller = Controller()
        velocidad = []
        ut = []
        coordenadax = []
        Velocidad_de_referencia = 50.0

        controller.Init(Kp, Ki, Kd)
        controller.Set_reference(Velocidad_de_referencia)

        for ite in range(320):
            x, y = controller.Exec_controller_cycle()
            velocidad.append(x)
            ut.append(y)
            coordenadax.append(ite)

        ax.plot(coordenadax, velocidad, linewidth=2.0)
        ax.set_title('Velocidad angular')
        ax.grid(axis='x', color='0.95')
        ax.grid(axis='y', color='0.95')

        ax2.plot(coordenadax, ut, linewidth=2.0)
        ax2.set_title('Se\u00f1al de control (Voltaje)')
        ax2.grid(axis='x', color='0.95')
        ax2.grid(axis='y', color='0.95')

        P.Init(velocidad, Velocidad_de_referencia)
        o, d, Ess, Ts = P.Calcula_indexes()
        print(f"Overshoot: {o}", flush=True)
        print(f"d: {d}", flush=True)
        print(f"Ess: {Ess}", flush=True)
        print(f"Ts: {Ts}", flush=True)
        plt.show()


def main(args=None):
    rclpy.init(args=args)

    population_size = 100
    chromosome_length = 3
    generations = 200
    mutation_rate = 0.1
    crossover_rate = 0.6

    gen = Genetico()
    try:
        best_chromosome = gen.genetic_algorithm(
            population_size, chromosome_length, generations, mutation_rate, crossover_rate
        )

        print(f"Mejor cromosoma: {best_chromosome}", flush=True)
        BC = best_chromosome[0]
        DC = dibujacontrol()
        DC.dibujar(BC[0], BC[1], BC[2])
    except KeyboardInterrupt:
        gen.get_logger().warning('Ejecucion interrumpida por el usuario (Ctrl+C)')
    finally:
        gen.destroy_node()
        rclpy.try_shutdown()


if __name__ == '__main__':
    main()
