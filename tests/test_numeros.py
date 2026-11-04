from brain.numeros import operador


def test_string_valido():
    op = operador()
    assert op.calculador("7", 10) == "7"


def test_int_valido():
    op = operador()
    assert op.calculador(7, 10) == "7"


def test_basura():
    op = operador()
    assert op.calculador("x", 10) is None


def test_fuera_de_rango():
    op = operador()
    assert op.calculador("99", 10) is None


def test_mezclado():
    op = operador()
    assert op.calculador("3x", 10) is None


def test_vacio():
    op = operador()
    assert op.calculador("", 10) is None


def test_negativo():
    op = operador()
    assert op.calculador("-1", 10) is None


def test_cero():
    op = operador()
    assert op.calculador("0", 10) == "0"
