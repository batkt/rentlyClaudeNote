// Windows Job Object: нэг ажлын Claude ба түүний асаасан бүх дэд процессыг
// (dev server, хөтөч, MCP, script) нэг бүлэг болгоно.
//
//  - Бүлгийн handle хаагдахад (ажил дуусах, цуцлах, timeout, service зогсох/унах)
//    Windows бүлгийн бүх процессыг унтраана. `kill_on_drop` зөвхөн claude.exe-г
//    унтраадаг тул дангаараа хангалтгүй.
//  - RAM, CPU-ийн дээд хязгаар, доогуур priority: ажил компьютерийг гацаахгүй.

use std::{
    io,
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    ptr::{null, null_mut},
};
use windows_sys::Win32::System::{
    JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectCpuRateControlInformation,
        JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
        JOBOBJECTINFOCLASS, JOBOBJECT_CPU_RATE_CONTROL_INFORMATION,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_CPU_RATE_CONTROL_ENABLE,
        JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP, JOB_OBJECT_LIMIT_JOB_MEMORY,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PRIORITY_CLASS,
    },
    SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    Threading::BELOW_NORMAL_PRIORITY_CLASS,
};

pub struct Buleg(OwnedHandle);

fn shalga(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

impl Buleg {
    /// `ram_gb`: бүлгийн нийт санах ой, `cpu_khuvi`: компьютерийн нийт CPU-ийн хувь.
    /// 0 бол тухайн хязгааргүй.
    pub fn shine(ram_gb: u32, cpu_khuvi: u32) -> io::Result<Self> {
        if cpu_khuvi > 100 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "cpu_khuvi 0-100 байна",
            ));
        }
        // SAFETY: null аргумент зөвшөөрөгдсөн (нэргүй, өвлөгдөхгүй handle); алдааг доор шалгана.
        let h = unsafe { CreateJobObjectW(null(), null()) };
        if h.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: h нь дөнгөж үүсгэсэн, өөр эзэнгүй хүчинтэй handle.
        let buleg = Self(unsafe { OwnedHandle::from_raw_handle(h) });

        let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        l.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_PRIORITY_CLASS;
        l.BasicLimitInformation.PriorityClass = BELOW_NORMAL_PRIORITY_CLASS;
        if ram_gb > 0 {
            l.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_JOB_MEMORY;
            l.JobMemoryLimit = (ram_gb as usize).saturating_mul(1 << 30);
        }
        buleg.tokhiruulya(JobObjectExtendedLimitInformation, &l)?;

        if cpu_khuvi > 0 {
            let mut c = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION::default();
            c.ControlFlags =
                JOB_OBJECT_CPU_RATE_CONTROL_ENABLE | JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP;
            c.Anonymous.CpuRate = cpu_khuvi * 100; // 1/100 хувиар
            buleg.tokhiruulya(JobObjectCpuRateControlInformation, &c)?;
        }
        Ok(buleg)
    }

    fn tokhiruulya<T>(&self, angi: JOBOBJECTINFOCLASS, v: &T) -> io::Result<()> {
        // SAFETY: v нь angi-д тохирох бүтэц (дээрх хоёр дуудлага), хэмжээ нь T-ийнх.
        shalga(unsafe {
            SetInformationJobObject(
                self.0.as_raw_handle(),
                angi,
                (v as *const T).cast(),
                size_of::<T>() as u32,
            )
        })
    }

    /// Процессыг бүлэгт оруулна; үүнээс хойш түүний асаасан бүх процесс бүлэгт орно.
    pub fn nemye(&self, protsess: RawHandle) -> io::Result<()> {
        // SAFETY: хоёр handle хоёул дуудлагын туршид амьд.
        shalga(unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), protsess) })
    }

    /// Бүлгийн нийт санах ойн (commit) хамгийн их хэрэглээ, byte.
    pub fn ram_deed(&self) -> io::Result<u64> {
        let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        // SAFETY: handle амьд, l нь ангидаа тохирох бүтэц, хэмжээ нь түүнийх.
        shalga(unsafe {
            QueryInformationJobObject(
                self.0.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&mut l as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                null_mut(),
            )
        })?;
        Ok(l.PeakJobMemoryUsed as u64)
    }

    /// Бүлгийн үлдсэн бүх процессыг унтраана.
    pub fn untraaya(&self) -> io::Result<()> {
        // SAFETY: handle амьд.
        shalga(unsafe { TerminateJobObject(self.0.as_raw_handle(), 1) })
    }
}

/// Компьютерийн сул санах ой (RAM + pagefile-ийн commit), byte. Дуусвал аль ч процесс унаж болно.
pub fn suld_sanakh_oi() -> io::Result<u64> {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: m хүчинтэй, dwLength тавигдсан.
    shalga(unsafe { GlobalMemoryStatusEx(&mut m) })?;
    Ok(m.ullAvailPageFile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    /// stdin-ээс өгөгдөл ирэхийг хүлээгээд `mb` санах ой авна — бүлэгт орсны дараа эхэлнэ.
    fn sanakh_oi_avna(ram_gb: u32, mb: u32) -> (bool, u64) {
        let js = format!(
            "process.stdin.once('data',()=>{{const a=[];for(let i=0;i<{mb}/64;i++)a.push(Buffer.alloc(64<<20,1));process.exit(0)}})"
        );
        let b = Buleg::shine(ram_gb, 50).unwrap();
        let mut c = Command::new("node")
            .args(["-e", &js])
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        b.nemye(c.as_raw_handle()).unwrap();
        io::Write::write_all(c.stdin.as_mut().unwrap(), b"x\n").unwrap();
        (c.wait().unwrap().success(), b.ram_deed().unwrap())
    }

    #[test]
    fn ram_khyazgaar_uilchilne() {
        assert!(sanakh_oi_avna(1, 256).0);
        assert!(!sanakh_oi_avna(1, 1536).0);
    }

    #[test]
    fn ram_deed_protsess_garsnii_daraa_ch_khadgalagdana() {
        let (_, deed) = sanakh_oi_avna(1, 256);
        assert!((256 << 20..1 << 30).contains(&deed), "{deed}");
        // Хязгаарт тулсан: сүүлийн 64 MB хүсэлт багтаагүй
        let (_, deed) = sanakh_oi_avna(1, 1536);
        assert!(deed >= (1 << 30) - (64 << 20), "{deed}");
    }

    #[test]
    fn suld_sanakh_oi_unshina() {
        let b = suld_sanakh_oi().unwrap();
        assert!((1 << 20..1 << 44).contains(&b), "{b}");
    }

    #[test]
    fn khyazgaar_shalgalt() {
        assert!(Buleg::shine(0, 0).is_ok());
        assert!(Buleg::shine(6, 100).is_ok());
        assert!(Buleg::shine(6, 101).is_err());
    }
}
