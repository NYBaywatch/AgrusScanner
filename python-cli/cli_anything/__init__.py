"""cli_anything namespace package.

Kept as an extendable namespace so multiple ``cli-anything-*`` harnesses can
share the ``cli_anything`` import root without colliding.
"""

from pkgutil import extend_path

__path__ = extend_path(__path__, __name__)
