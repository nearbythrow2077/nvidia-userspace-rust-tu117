set pagination off
set confirm off
set disable-randomization off
set breakpoint pending on
break cuGetProcAddress
commands
silent
printf "PROC1 %s %d %llu\n", (char *)$rdi, $edx, $rcx
continue
end
break cuGetProcAddress_v2
commands
silent
printf "PROC2 %s %d %llu\n", (char *)$rdi, $edx, $rcx
continue
end
# Linux x86-64 SysV. Only record table headers on a successful return.
python
def word(address):
    return int.from_bytes(gdb.selected_inferior().read_memory(address, 8), "little")

class Slot(gdb.Breakpoint):
    def __init__(self, address, uuid, offset):
        super().__init__("*%#x" % address, internal=True)
        self.uuid, self.offset = uuid, offset

    def stop(self):
        print("ENTRY", self.uuid, self.offset)
        return False

class TableReturn(gdb.FinishBreakpoint):
    def __init__(self):
        super().__init__(gdb.newest_frame(), internal=True)
        self.slot = int(gdb.parse_and_eval("$rdi"))
        uuid = int(gdb.parse_and_eval("$rsi"))
        self.uuid = gdb.selected_inferior().read_memory(uuid, 16).tobytes().hex()

    def stop(self):
        status = int(gdb.parse_and_eval("$eax"))
        header = "-"
        if status == 0 and word(self.slot):
            first = word(word(self.slot))
            header = str(first) if first <= 4096 else "large"
            # The observed small values are candidate byte lengths only.
            # For the other layout inspect only the observed first word.
            table = word(self.slot)
            offsets = range(8, first, 8) if first in (24, 56, 104) else [0]
            for offset in offsets:
                address = word(table + offset)
                origin = gdb.solib_name(address)
                if origin and "/libcuda.so" in origin:
                    Slot(address, self.uuid, offset)
        print("TABLE", self.uuid, status, header)
        return False

class TableEntry(gdb.Breakpoint):
    def stop(self):
        TableReturn()
        return False

TableEntry("cuGetExportTable")
end
run
