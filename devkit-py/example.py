import asyncio
import os
from devkit import AsyncDevKit

async def main():
    # Initialize the SDK
    # It will try to find the binary automatically, but we can also specify it
    sdk = AsyncDevKit()
    print(f"Using devkit-rs binary at: {sdk.binary_path}")

    try:
        # 1. List top processes
        print("\n--- Top 5 Processes by CPU ---")
        processes = await sdk.sys_proc(sort="cpu", limit=5)
        for proc in processes:
            print(f"PID: {proc.pid} | Name: {proc.name} | CPU: {proc.cpu_usage:.1f}% | Mem: {proc.memory_mb} MB")

        # 2. List open ports (macOS)
        print("\n--- Listening Ports ---")
        ports = await sdk.sys_port()
        for p in ports[:10]: # Show first 10
            print(f"Port: {p.port} | PID: {p.pid} | Process: {p.process_name}")

    except Exception as e:
        print(f"Error: {e}")

if __name__ == "__main__":
    asyncio.run(main())
