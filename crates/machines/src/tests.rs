//! Definitions and records as they are on a computer, and libvirt's side
//! answered by a daemon of the tests' own.

mod asking;
mod daemon;
mod reading;

/// A machine's definition, as libvirt and a unit's record write one.
fn definition(name: &str, cid: u32, notes: &str) -> String {
    format!(
        "<domain type='kvm' id='3'>
           <name>{name}</name>
           <uuid>6f0c2f0e-6a5b-4f0e-8a51-2b5d3f1c9a77</uuid>
           <metadata>
             <other:machine xmlns:other='https://example.org/'>
               <other:person>mallory</other:person>
             </other:machine>
             <pm:machine xmlns:pm=\"https://losos-project.github.io/xmlns/pm-machine/1\">{notes}</pm:machine>
           </metadata>
           <devices><vsock model='virtio'><cid auto='no' address='{cid}'/></vsock></devices>
         </domain>"
    )
}
