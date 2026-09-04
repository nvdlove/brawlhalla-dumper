#!/usr/bin/env python3
"""Phase 3C Gate A preflight fixes (one-shot, do not re-run).

1. src/live/pe.rs: parse IMAGE_FILE_HEADER.Machine as u16 and expose
   NumberOfSections (u16) separately; regression test proves the old 4-byte
   read cannot pass.
2. src/live/process.rs: ARM64 pointer width is 64 (not 32); regression test.
3. src/live/fingerprint.rs: adapt dummy_pe + round-trip test to the new model.
4. src/live/cmds.rs: pe_machine emits `machine as u32`.
"""
import io
import sys


def patch(path, replacements):
    s = io.open(path, encoding='utf-8').read()
    for name, old, new in replacements:
        if old in s:
            s = s.replace(old, new, 1)
            print(f'  OK   {name}')
        else:
            print(f'  SKIP {name} (pattern not found)')
            sys.exit(1)
    io.open(path, 'w', encoding='utf-8', newline='').write(s)


print('== src/live/pe.rs ==')
patch('src/live/pe.rs', [
    ('struct fields',
     '''    /// `IMAGE_FILE_HEADER.Machine`.
    pub machine: u32,
    /// `IMAGE_FILE_HEADER.TimeDateStamp`.
    pub timestamp: u32,''',
     '''    /// `IMAGE_FILE_HEADER.Machine` (16-bit).
    pub machine: u16,
    /// `IMAGE_FILE_HEADER.NumberOfSections` (16-bit).
    pub number_of_sections: u16,
    /// `IMAGE_FILE_HEADER.TimeDateStamp`.
    pub timestamp: u32,'''),
    ('non-PE branch',
     '''            pe_ok: false,
            machine: 0,
            timestamp: 0,
            size_of_image: 0,
        });''',
     '''            pe_ok: false,
            machine: 0,
            number_of_sections: 0,
            timestamp: 0,
            size_of_image: 0,
        });'''),
    ('field parsing',
     '''    let machine = u32::from_le_bytes(data[e_lfanew + 4..e_lfanew + 8].try_into().ok()?);
    let timestamp = u32::from_le_bytes(data[e_lfanew + 8..e_lfanew + 12].try_into().ok()?);''',
     '''    // IMAGE_FILE_HEADER layout (all offsets relative to the PE signature):
    //   +0x00 Signature(4) +0x04 Machine(2) +0x06 NumberOfSections(2)
    //   +0x08 TimeDateStamp(4) +0x0C PointerToSymbolTable(4)
    //   +0x10 NumberOfSymbols(4) +0x14 SizeOfOptionalHeader(2)
    //   +0x16 Characteristics(2)
    // Machine is a 16-bit field; the next 16 bits are NumberOfSections.
    let machine = u16::from_le_bytes(data[e_lfanew + 4..e_lfanew + 6].try_into().ok()?);
    let number_of_sections =
        u16::from_le_bytes(data[e_lfanew + 6..e_lfanew + 8].try_into().ok()?);
    let timestamp = u32::from_le_bytes(data[e_lfanew + 8..e_lfanew + 12].try_into().ok()?);'''),
    ('final init',
     '''        mz_ok: true,
        pe_ok: true,
        machine,
        timestamp,
        size_of_image,
    })''',
     '''        mz_ok: true,
        pe_ok: true,
        machine,
        number_of_sections,
        timestamp,
        size_of_image,
    })'''),
    ('make_pe helper',
     '''    fn make_pe(machine: u16, timestamp: u32, size_of_image: u32) -> Vec<u8> {
        let mut data = vec![0u8; 0x1000];
        data[0] = b'M';
        data[1] = b'Z';
        data[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        data[0x80..0x84].copy_from_slice(b"PE\\0\\0");
        data[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
        data[0x88..0x8C].copy_from_slice(&timestamp.to_le_bytes());''',
     '''    fn make_pe(
        machine: u16,
        number_of_sections: u16,
        timestamp: u32,
        size_of_image: u32,
    ) -> Vec<u8> {
        let mut data = vec![0u8; 0x1000];
        data[0] = b'M';
        data[1] = b'Z';
        data[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        data[0x80..0x84].copy_from_slice(b"PE\\0\\0");
        data[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
        data[0x86..0x88].copy_from_slice(&number_of_sections.to_le_bytes());
        data[0x88..0x8C].copy_from_slice(&timestamp.to_le_bytes());'''),
    ('test call sites parses_valid_pe',
     '''        let data = make_pe(0x8664, 0x5A1B2C3D, 0x400000);
        let h = parse_pe(&data).unwrap();
        assert!(h.is_pe());
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.timestamp, 0x5A1B2C3D);
        assert_eq!(h.size_of_image, 0x400000);''',
     '''        let data = make_pe(0x8664, 5, 0x5A1B2C3D, 0x400000);
        let h = parse_pe(&data).unwrap();
        assert!(h.is_pe());
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.number_of_sections, 5);
        assert_eq!(h.timestamp, 0x5A1B2C3D);
        assert_eq!(h.size_of_image, 0x400000);'''),
    ('test call sites rejects_non_pe',
     '''        let mut data = make_pe(0x8664, 0, 0);''',
     '''        let mut data = make_pe(0x8664, 0, 0, 0);'''),
    ('test call sites truncated',
     '''        let data = make_pe(0x8664, 0, 0);
        assert!(parse_pe(&data[..0x40]).is_none());''',
     '''        let data = make_pe(0x8664, 0, 0, 0);
        assert!(parse_pe(&data[..0x40]).is_none());'''),
    ('regression test for 16-bit machine',
     '''    #[test]
    fn sha256_known_vectors() {''',
     '''    #[test]
    fn machine_is_read_as_16_bits_with_nonzero_sections() {
        // NumberOfSections = 0x0005 sits in the high 16 bits that the old
        // 4-byte u32 read would have folded into `machine` (0x00058664).
        let data = make_pe(0x8664, 0x0005, 0x5A1B2C3D, 0x400000);
        let h = parse_pe(&data).unwrap();
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.number_of_sections, 5);
        // The combined 32-bit word at e_lfanew+4 must NOT equal the machine.
        let combined =
            u32::from_le_bytes(data[0x84..0x88].try_into().unwrap());
        assert_ne!(combined, h.machine as u32);
        assert_eq!(h.machine, 0x8664);
    }

    #[test]
    fn sha256_known_vectors() {'''),
])

print('== src/live/process.rs ==')
patch('src/live/process.rs', [
    ('arm64 pointer width',
     '''        match self {
            Arch::X86_64 => 64,
            Arch::X86 | Arch::Arm64 => 32,
        }''',
     '''        match self {
            Arch::X86_64 => 64,
            Arch::Arm64 => 64,
            Arch::X86 => 32,
        }'''),
    ('regression test',
     '''        assert_eq!(Arch::X86.pointer_width(), 32);
        assert_eq!(Arch::X86_64.pointer_width(), 64);
    }''',
     '''        assert_eq!(Arch::X86.pointer_width(), 32);
        assert_eq!(Arch::X86_64.pointer_width(), 64);
        assert_eq!(Arch::Arm64.pointer_width(), 64);
    }'''),
])

print('== src/live/fingerprint.rs ==')
patch('src/live/fingerprint.rs', [
    ('dummy_pe signature',
     '''    fn dummy_pe(machine: u32, timestamp: u32, size: u32) -> Option<PeHeader> {
        Some(PeHeader {
            mz_ok: true,
            pe_ok: true,
            machine,
            timestamp,
            size_of_image: size,
        })
    }''',
     '''    fn dummy_pe(machine: u16, timestamp: u32, size: u32) -> Option<PeHeader> {
        Some(PeHeader {
            mz_ok: true,
            pe_ok: true,
            machine,
            number_of_sections: 0,
            timestamp,
            size_of_image: size,
        })
    }'''),
    ('round-trip sections write',
     '''        data[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        data[0x88..0x8C].copy_from_slice(&0x5A1B2C3Du32.to_le_bytes());''',
     '''        data[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        data[0x86..0x88].copy_from_slice(&0x0007u16.to_le_bytes());
        data[0x88..0x8C].copy_from_slice(&0x5A1B2C3Du32.to_le_bytes());'''),
    ('round-trip assertions',
     '''        let h = parse_pe(&data).unwrap();
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.size_of_image, 0x400000);
    }''',
     '''        let h = parse_pe(&data).unwrap();
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.number_of_sections, 7);
        assert_eq!(h.size_of_image, 0x400000);
    }'''),
])

print('== src/live/cmds.rs ==')
patch('src/live/cmds.rs', [
    ('process pe_machine cast',
     '''                pe_machine: disk_pe.map(|p| p.machine).unwrap_or(0),''',
     '''                pe_machine: disk_pe.map(|p| p.machine as u32).unwrap_or(0),'''),
    ('air pe_machine cast',
     '''                pe_machine: air_pe.map(|p| p.machine).unwrap_or(0),''',
     '''                pe_machine: air_pe.map(|p| p.machine as u32).unwrap_or(0),'''),
])

print('ALL GATE A FIXES APPLIED')
