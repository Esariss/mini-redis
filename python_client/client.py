import socket

HOST = "127.0.0.1"
PORT = 6379

def main():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as client:
        client.connect((HOST, PORT))

        reader = client.makefile("r", encoding="utf-8")

        while True:
            command = input("\n> ")

            if command == "exit":
                break

            client.sendall((command + "\n").encode("utf-8"))

            while True:
                response = reader.readline()

                if not response:
                    return

                if response.strip() == "END":
                    break

                print(response, end="")

if __name__ == "__main__":
    main()