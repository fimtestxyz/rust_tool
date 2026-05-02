from pydantic import BaseModel
from typing import List, Optional

class ProcessInfo(BaseModel):
    pid: int
    name: str
    cpu_usage: float
    memory_mb: int

class PortMapping(BaseModel):
    port: int
    pid: int
    process_name: str

class SystemMetrics(BaseModel):
    # This matches the 'sys top' output format if we decide to expose it via JSON later
    total_memory_mb: int
    used_memory_mb: int
    cpu_cores: int
    avg_cpu_usage: float
