default = 10


class operador:
    def __init__(Self):
        Self.lista = []

    def calculador(self, dato=None, limite=None):
        if limite == None:
            limite = default
        if dato == None:
            return None
        dato = str(dato)
        for i in range(0, limite, 1):
            valor = str(i)
            if valor == dato:
                return valor

    def listar(self, dato, limite=None):
        if limite == None:
            limite = default
        dato = str(dato)
        for i in range(0, limite, 1):
            valor = str(i)
            if valor == dato:
                self.lista.append(valor)
        return self.lista
