from oxocard import *


def draw(offset: int) -> None:
    for i in range(8):
        dot(i, (i + offset) % 8, CYAN)


enableRepaint(False)
offset = 0
while True:
    clear()
    draw(offset)
    repaint()
    offset += 1
    sleep(0.1)
