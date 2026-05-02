import asyncio
import json
import os
import shutil
from typing import List, Optional, Type, TypeVar, Any
from .models import ProcessInfo, PortMapping

T = TypeVar("T")

class DevKitError(Exception):
    """Raised when devkit-rs returns an error."""
    pass

class AsyncDevKit:
    def __init__(self, binary_path: Optional[str] = None):
        self.binary_path = binary_path or self._find_binary()

    def _find_binary(self) -> str:
        # Check environment variable first
        env_path = os.environ.get("DEVKIT_RS_PATH")
        if env_path:
            return env_path
        
        # Check common paths or PATH
        path = shutil.which("devkit-rs")
        if path:
            return path
        
        # Default to a local build path if it exists for development
        local_path = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../devkit-rs/target/debug/devkit-rs"))
        if os.path.exists(local_path):
            return local_path
            
        raise DevKitError("devkit-rs binary not found. Please set DEVKIT_RS_PATH or ensure it is in your PATH.")

    async def _run_command(self, args: List[str], model: Optional[Type[T]] = None) -> Any:
        full_args = [self.binary_path, "--json"] + args
        
        process = await asyncio.create_subprocess_exec(
            *full_args,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE
        )
        
        stdout, stderr = await process.communicate()
        
        if process.returncode != 0:
            error_msg = stderr.decode().strip() or stdout.decode().strip()
            raise DevKitError(f"Command failed with exit code {process.returncode}: {error_msg}")
        
        output = stdout.decode().strip()
        if not output:
            return None
            
        try:
            data = json.loads(output)
            if model:
                if isinstance(data, list):
                    return [model.model_validate(item) for item in data]
                return model.model_validate(data)
            return data
        except (json.JSONDecodeError, ValueError) as e:
            raise DevKitError(f"Failed to parse JSON output: {e}\nOutput was: {output}")

    async def sys_proc(self, sort: str = "cpu", limit: Optional[int] = None) -> List[ProcessInfo]:
        args = ["sys", "proc", "--sort", sort]
        if limit:
            args.extend(["--limit", str(limit)])
        return await self._run_command(args, ProcessInfo)

    async def sys_port(self, port: Optional[int] = None) -> List[PortMapping]:
        args = ["sys", "port"]
        if port:
            args.append(str(port))
        return await self._run_command(args, PortMapping)

    async def sys_kill(self, pid: int, force: bool = False) -> bool:
        args = ["sys", "kill", str(pid)]
        if force:
            args.append("--force")
        await self._run_command(args)
        return True

    async def media_convert_image(self, input_path: str, output_path: str, format: str = "webp", quality: int = 80):
        args = [
            "media", "convert-image",
            "--input", input_path,
            "--output", output_path,
            "--img-format", format,
            "--quality", str(quality)
        ]
        # Media commands might not return JSON yet, but we'll try
        return await self._run_command(args)
