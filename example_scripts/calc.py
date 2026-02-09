import sys

def add(a, b):
    return float(a) + float(b)

if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("Usage: python calc.py <num1> <num2>")
        print("Example: python calc.py 5 10")
    else:
        try:
            result = add(sys.argv[1], sys.argv[2])
            print(f"Result: {sys.argv[1]} + {sys.argv[2]} = {result}")
        except ValueError:
            print("Error: Please provide valid numbers.")
