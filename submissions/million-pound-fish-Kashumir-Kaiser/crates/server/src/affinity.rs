//! Optional Linux CPU placement. No automatic pinning, RT policy, or
//! privilege escalation. Honor inherited cpusets and cgroup restrictions.
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub enum Role { Fan, Io, Send, Sim, Fish }
const NAMES: [&str;5] = ["TIDE_PIN_FAN","TIDE_PIN_IO","TIDE_PIN_SEND","TIDE_PIN_SIM","TIDE_PIN_FISH"];
static CONFIG: OnceLock<[Vec<usize>;5]> = OnceLock::new();

fn parse_list(text: &str, allowed: &[usize]) -> Result<Vec<usize>,String> {
    let mut result = Vec::new();
    if text.is_empty() || text == "off" { return Ok(result); }
    let max = allowed.iter().copied().max().ok_or("empty allowed CPU set")?;
    for part in text.split(',') {
        let parse = |s: &str| s.parse::<usize>().map_err(|_| format!("invalid CPU {s:?}"));
        let (lo,hi) = match part.split_once('-') {
            Some((a,b)) => (parse(a)?,parse(b)?),
            None => { let a = parse(part)?; (a,a) }
        };
        if lo > hi || hi > max { return Err(format!("invalid CPU range {part:?}")); }
        for cpu in lo..=hi {
            if !allowed.contains(&cpu) { return Err(format!("CPU {cpu} is not in the inherited CPU set")); }
            if result.contains(&cpu) { return Err(format!("duplicate CPU {cpu}")); }
            result.push(cpu);
        }
    }
    Ok(result)
}

#[cfg(target_os = "linux")]
fn allowed() -> std::io::Result<Vec<usize>> {
    // SAFETY: zeroed cpu_set_t is a valid empty set. The size supplied to
    // sched_getaffinity matches the allocation; CPU_ISSET indices are bounded.
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        if libc::sched_getaffinity(0,std::mem::size_of_val(&set),&mut set) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok((0..libc::CPU_SETSIZE as usize).filter(|&cpu| libc::CPU_ISSET(cpu,&set)).collect())
    }
}

pub fn init() {
    let requests: [String;5] = std::array::from_fn(|i| std::env::var(NAMES[i]).unwrap_or_default());
    if requests.iter().all(|s| s.is_empty() || s == "off") { return; }
    #[cfg(not(target_os = "linux"))]
    panic!("TIDE_PIN_* requires Linux");
    #[cfg(target_os = "linux")]
    {
        let allowed = allowed().expect("sched_getaffinity");
        let config = std::array::from_fn(|i| {
            let cpus = parse_list(&requests[i],&allowed).unwrap_or_else(|e| panic!("{}: {e}",NAMES[i]));
            if matches!(i,3|4) && cpus.len() > 1 {
                panic!("{} accepts one CPU",NAMES[i]);
            }
            if !cpus.is_empty() { eprintln!("{}={cpus:?}",NAMES[i]); }
            cpus
        });
        CONFIG.set(config).expect("affinity initialized once");
    }
}

pub fn pin(role: Role, index: usize) {
    let Some(config) = CONFIG.get() else { return; };
    let cpus = &config[role as usize];
    if cpus.is_empty() { return; }
    let cpu = cpus[index % cpus.len()];
    #[cfg(target_os = "linux")]
    unsafe {
        // CPU was validated against the original mask and CPU_SETSIZE.
        // pid=0 applies to the calling thread only.
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu,&mut set);
        if libc::sched_setaffinity(0,std::mem::size_of_val(&set),&set) != 0 {
            eprintln!("CPU affinity {} CPU {cpu}: {}",NAMES[role as usize],std::io::Error::last_os_error());
            std::process::exit(1);
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = cpu;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_lists_respect_noncontiguous_allowed_set() {
        let allowed = [2,3,4,8,11];
        assert_eq!(parse_list("8,2-4,11",&allowed).unwrap(),vec![8,2,3,4,11]);
        assert!(parse_list("off",&allowed).unwrap().is_empty());
        assert!(parse_list("",&allowed).unwrap().is_empty());
        for invalid in ["0","2-8","4-2","2,2","2,","x","2-99999999999999999999999"] {
            assert!(parse_list(invalid,&allowed).is_err(),"{invalid}");
        }
    }
}
