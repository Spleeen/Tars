// Tars - Mesures réseau locales sur demande - 01/01/2027 - Nicolas Richard
use super::*;
type SocketKey=(u32,u32,u32,u32,u32);
#[derive(Default)]
pub(super) struct NetData{next:u64,id:u32,dns:String,ping:Option<u32>,stamp:u64,totals:HashMap<SocketKey,u64>}
unsafe fn v4(a:SOCKET_ADDRESS)->Option<u32>{
    if a.lpSockaddr.is_null()||a.iSockaddrLength<size_of::<SOCKADDR_IN>()as i32||(*a.lpSockaddr).sa_family!=AF_INET{return None;}
    Some((*(a.lpSockaddr as *const SOCKADDR_IN)).sin_addr.S_un.S_addr)
}
unsafe fn details(index:u32)->(String,Option<u32>){
    let mut buffer=vec![0u64;4096];let mut len=(buffer.len()*8)as u32;
    let flags=GAA_FLAG_INCLUDE_GATEWAYS|GAA_FLAG_SKIP_ANYCAST|GAA_FLAG_SKIP_MULTICAST|GAA_FLAG_SKIP_UNICAST;
    let mut rc=GetAdaptersAddresses(AF_INET as u32,flags,null(),buffer.as_mut_ptr().cast(),&mut len);
    if rc==ERROR_BUFFER_OVERFLOW&&len<1024*1024{
        buffer.resize(len as usize/8+1,0);rc=GetAdaptersAddresses(AF_INET as u32,flags,null(),buffer.as_mut_ptr().cast(),&mut len);
    }
    if rc==0{
        let mut adapter=buffer.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        while let Some(a)=adapter.as_ref(){
            if a.Anonymous1.Anonymous.IfIndex==index{
                let dns=a.FirstDnsServerAddress.as_ref().and_then(|d|v4(d.Address)).map(|n|std::net::Ipv4Addr::from(n.to_ne_bytes()).to_string()).unwrap_or_default();
                let mut ping=None;
                if let Some(gate)=a.FirstGatewayAddress.as_ref().and_then(|g|v4(g.Address)).filter(|&x|x!=0){
                    let handle=IcmpCreateFile();
                    if handle!=INVALID_HANDLE_VALUE&&!handle.is_null(){
                        let mut reply=[0u64;16];let data=[0u8;4];
                        if IcmpSendEcho(handle,gate,data.as_ptr().cast(),4,null(),reply.as_mut_ptr().cast(),128,80)>0{
                            let r=&*reply.as_ptr().cast::<ICMP_ECHO_REPLY>();if r.Status==0{ping=Some(r.RoundTripTime);}
                        }
                        IcmpCloseHandle(handle);
                    }
                }
                return(dns,ping);
            }
            adapter=a.Next;
        }
    }
    Default::default()
}
impl NetData{
    pub(super) unsafe fn read(&mut self,f:&mut Frame,p:&Prefs){
        if self.id!=f.index||f.ms>=self.next{
            self.id=f.index;self.next=f.ms+15000;(self.dns,self.ping)=details(f.index);
        }
        if p.on(Dns){f.dns.clone_from(&self.dns);}f.ping=self.ping;
    }
    pub(super) unsafe fn apps(&mut self,f:&mut Frame)->HashMap<u32,f64>{
        let mut counts=HashMap::new();let mut rates=HashMap::new();let mut new=HashMap::new();
        let mut len=0;let af=AF_INET as u32;
        let class=TCP_TABLE_OWNER_PID_CONNECTIONS;
        GetExtendedTcpTable(null_mut(),&mut len,0,af,class,0);
        if len<4||len>4_000_000{return counts}
        let mut words=vec![0u32;len as usize/4+256];len=(words.len()*4)as u32;
        if GetExtendedTcpTable(words.as_mut_ptr().cast(),&mut len,0,af,class,0)!=0{return counts;}
        let n=(words[0]as usize).min((words.len()-1)*4/size_of::<MIB_TCPROW_OWNER_PID>());
        let secs=f.ms.saturating_sub(self.stamp)as f64*0.001;
        let local=f.ip.parse::<std::net::Ipv4Addr>().ok().map(|a|u32::from_ne_bytes(a.octets()));
        for row in std::slice::from_raw_parts(words.as_ptr().add(1).cast::<MIB_TCPROW_OWNER_PID>(),n){
            if row.dwState!=5||row.dwOwningPid==0||local.is_some_and(|x|x!=row.dwLocalAddr)||row.dwLocalAddr.to_ne_bytes()[0]==127{continue;}
            let pid=row.dwOwningPid;*counts.entry(pid).or_insert(0.)+=1.;
            let mut data=TCP_ESTATS_DATA_ROD_v0::default();let mut enabled=0u8;
            let r=MIB_TCPROW_LH{Anonymous:MIB_TCPROW_LH_0{dwState:row.dwState},dwLocalAddr:row.dwLocalAddr,dwRemoteAddr:row.dwRemoteAddr,dwLocalPort:row.dwLocalPort,dwRemotePort:row.dwRemotePort};
            if GetPerTcpConnectionEStats(&r,TcpConnectionEstatsData,&mut enabled,0,1,null_mut(),0,0,(&mut data as *mut TCP_ESTATS_DATA_ROD_v0).cast(),0,size_of::<TCP_ESTATS_DATA_ROD_v0>()as u32)!=0||enabled!=1{continue;}
            let key=(pid,r.dwLocalAddr,r.dwLocalPort,r.dwRemoteAddr,r.dwRemotePort);
            let total=data.DataBytesIn.saturating_add(data.DataBytesOut);
            if let Some(&v)=self.totals.get(&key).filter(|_|(0.05..=15.).contains(&secs)){
                *rates.entry(pid).or_insert(0.)+=total.saturating_sub(v)as f64/secs;
            }
            new.insert(key,total);
        }
        self.totals=new;self.stamp=f.ms;f.tcp_bytes=!rates.is_empty()&&self.totals.len()==counts.values().sum::<f64>()as usize;
        if f.tcp_bytes{rates}else{counts}
    }
}
