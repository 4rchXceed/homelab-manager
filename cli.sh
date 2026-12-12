if [ $# -ne 1 ]; then
    echo "Usage: $0 <socket_path>"
    exit 1
fi

nc -U "$1"
