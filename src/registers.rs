use crate::RawDataU64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regs<'a> {
    regs_mask: u64,
    raw_regs: RawDataU64<'a>,
}

impl<'a> Regs<'a> {
    pub fn new(regs_mask: u64, raw_regs: RawDataU64<'a>) -> Self {
        Self {
            regs_mask,
            raw_regs,
        }
    }

    pub fn get(&self, register: u64) -> Option<u64> {
        if self.regs_mask & (1 << register) == 0 {
            return None;
        }

        let mut index = 0;
        for i in 0..register {
            if self.regs_mask & (1 << i) != 0 {
                index += 1;
            }
        }
        self.raw_regs.get(index)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::constants::*;
    use crate::RawData;

    #[test]
    fn loongarch64_regs() {
        // The kernel stores the sampled registers in ascending register order.
        let mask = (1 << PERF_REG_LOONGARCH_PC)
            | (1 << PERF_REG_LOONGARCH_R1)
            | (1 << PERF_REG_LOONGARCH_R3)
            | (1 << PERF_REG_LOONGARCH_R22)
            | (1 << PERF_REG_LOONGARCH_R31);
        let values: [u64; 5] = [0x1_2000_0740, 0x1_2000_0800, 0x7fff_fb00, 0x7fff_fb40, 31];
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let raw_regs =
            RawDataU64::from_raw_data::<byteorder::LittleEndian>(RawData::from(&bytes[..]));
        let regs = Regs::new(mask, raw_regs);

        assert_eq!(regs.get(PERF_REG_LOONGARCH_PC), Some(values[0]));
        assert_eq!(regs.get(PERF_REG_LOONGARCH_R1), Some(values[1]));
        assert_eq!(regs.get(PERF_REG_LOONGARCH_R3), Some(values[2]));
        assert_eq!(regs.get(PERF_REG_LOONGARCH_R22), Some(values[3]));
        assert_eq!(regs.get(PERF_REG_LOONGARCH_R31), Some(values[4]));
        assert_eq!(regs.get(PERF_REG_LOONGARCH_R4), None);
    }
}
