import socket

HOST = "127.0.0.1"
PORT = 6379

def main():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as client:
        client.connect((HOST, PORT))

        while True:
            command = input("\n> ")

            if command == "exit":
                break

            client.sendall((command + "\n").encode("utf-8"))

            response = client.recv(4096)
            print(response.decode("utf-8"), end="")

if __name__ == "__main__":
    main()
