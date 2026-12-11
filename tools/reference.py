"""Regenerate opcode fingerprints from a local MAME src/devices/cpu/e0c6200.
Usage: python tools/reference.py PATH_TO_E0C6200_DIR
Requires clang++ and a trusted MAME source tree. No ROMs or MAME build needed.
"""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

directory = Path(sys.argv[1])
handlers = (directory / 'e0c6200op.cpp').read_text(encoding='utf8')
dispatch = (directory / 'e0c6200.cpp').read_text(encoding='utf8')
dispatch = dispatch[dispatch.index('void e0c6200_cpu_device::execute_one()'):]
code = handlers[handlers.index('// internal data memory'):] + '\n' + dispatch
code = (code.replace('e0c6200_cpu_device::', '')
        .replace('int condition)', 'int condition=1)')
        .replace('int decimal)', 'int decimal=0)'))
prelude = r"""
#include <cstdio>
#include <cstdint>
using u8=uint8_t; using u16=uint16_t; using u32=uint32_t;
constexpr int C_FLAG=1,Z_FLAG=2,D_FLAG=4,I_FLAG=8;
struct Unit {
  u8 m_a{},m_b{},m_xp{},m_xh{},m_xl{},m_yp{},m_yh{},m_yl{},m_f{},m_sp{};
  int m_icount=-5,m_npc=0,m_op{},m_pc{},m_jpc{},m_prev_pc{};
  bool m_possible_irq{},m_halt{},m_sleep{},illegal{};
  u8 mem[640]{};
  Unit* m_data=this;
  u8 read_byte(int a){return mem[a];}
  void write_byte(int a,u8 v){mem[a]=v&15;}
  void logerror(const char*,...){illegal=true;}
"""
runner = r"""
};
int main(){
  for(int op=0;op<4096;op++){
    u32 h=2166136261u;
    auto mix=[&](u32 val){ h=(h^val)*16777619u; };
    for(int seed=0;seed<64;seed++){
      Unit u;
      u.m_op=op;
      u32 s=(op+1)*7919+seed;
      auto rnd=[&](){s=s*1664525u+1013904223u;return s>>16;};
      u.m_f=seed&15; u.m_a=rnd()&15; u.m_b=rnd()&15;
      u.m_sp=(seed%4==0)?0:rnd()&255;
      u.m_xp=rnd()&1;u.m_xh=rnd()&15;u.m_xl=rnd()&15;
      u.m_yp=rnd()&1;u.m_yh=rnd()&15;u.m_yl=rnd()&15;
      u.m_prev_pc=(seed%3==0)?0xfff:rnd()%6144;
      u.m_pc=(u.m_prev_pc&4096)|((u.m_prev_pc+1)&4095);
      u.m_jpc=seed%2==0?rnd()&0x1f00:u.m_prev_pc&0x1f00;
      for(auto& v:u.mem) v=rnd()&15;
      u.execute_one();
      if(u.illegal||u.m_sleep){h=0;break;} // no SLP on the 6S46
      mix(-u.m_icount);mix(u.m_pc);mix(u.m_npc);mix(u.m_halt);
      mix(u.m_f);mix(u.m_a);mix(u.m_b);mix(u.m_sp);
      mix(u.m_xp*256+u.m_xh*16+u.m_xl);mix(u.m_yp*256+u.m_yh*16+u.m_yl);
      for(auto v:u.mem)mix(v);
    }
    printf("%08x\n",h);
  }
}
"""
with tempfile.TemporaryDirectory() as temp:
    path = Path(temp)
    src = path / 'cpu.cpp'
    src.write_text(prelude+code+runner,encoding='utf8')
    exe = path / ('compare.exe' if os.name=='nt' else 'compare')
    subprocess.run(['clang++','-std=c++17','-O2',str(src),'-o',str(exe)],check=True)
    values = subprocess.check_output([str(exe)],text=True).splitlines()
    assert len(values)==4096
    print(sum(v!='00000000' for v in values),'legal encodings')
    fixture = Path(__file__).resolve().parents[1] / 'tests' / 'opcode-hashes.txt'
    fixture.write_text('\n'.join(values)+'\n',encoding='ascii')
