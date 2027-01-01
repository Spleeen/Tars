// Tars - Contenu bilingue des réglages - 01/01/2027 - Nicolas Richard
impl Dialog{
    fn form(&mut self){
        let p=self.draft;let t=|a,b|p.t(a,b);
        match self.page{
            0=>{
                self.combo(t("Langue","Language"),Language,&["Français","English"],&[]);
                self.combo(t("Apparence","Appearance"),Appearance,&[t("Suivre le système","Use system setting"),t("Clair","Light"),t("Sombre","Dark")],&[]);
                self.combo(t("Actualisation","Update interval"),Seconds,&["1 s","2 s","5 s","10 s"],&[1,2,5,10]);
                self.combo(t("Couleur des courbes","Chart color"),Accent,&[t("Bleu","Blue"),t("Violet","Purple"),t("Turquoise","Teal"),"Orange",t("Monochrome","Monochrome"),t("Vert","Green")],&[]);
                self.y+=7;
                self.check(t("Ralentir les relevés en arrière-plan","Sample less often when idle"),Adaptive);
                self.check(t("Afficher les seuils en vert, orange et rouge","Use green, orange and red for thresholds"),Thresholds);
                self.check(t("Infobulles et détails au survol","Tooltips and chart details on hover"),Tooltips);
                self.check(t("Panneaux translucides","Translucent panels"),Glass);
                let login=self.add("Button",t("Lancer à l’ouverture de session","Start at sign-in"),Kind::Login,STARTUP,208,self.y,self.inner()+4,32,WS_TABSTOP|BS_AUTOCHECKBOX as u32);
                wnd(login,BM_SETCHECK,self.login as usize,0);
                if !self.testing&&!install::installed(){unsafe{EnableWindow(login,0);}}
                self.y+=44;
                
            }
            1=>{
                self.combo(t("Présentation","Taskbar style"),Mode,&[t("Chiffres et courbes","Numbers and charts"),"Compact",t("Courbes","Charts"),t("Combiné","Combined")],&[]);
                self.list(true,184);
                self.button(t("Monter","Move up"),UP,212,self.y,96);
                self.button(t("Descendre","Move down"),DOWN,316,self.y,110);
                self.button(t("Ancrer à droite","Dock right"),RESTORE,self.width-186,self.y,162);
                self.y+=42;
                self.check(t("Afficher les pourcentages","Show percentages"),Percent);
                self.hint(t("Glisse une ligne pour changer l’ordre.\r\nMaj + glisser déplace le groupe dans la barre.",
                    "Drag indicators over each other to reorder them. Shift + drag moves the group."),2);
            }
            2=>{
                self.check(t("Moyennes sur 1, 5 et 15 min","1, 5 and 15 minute averages"),LoadAvg);
                self.check(t("Fréquence d’horloge","Clock speed"),Frequency);
                self.check(t("Température","Temperature"),CpuTemp);
                self.check(t("Charge par cœur","Per-core load"),Cores);
                self.check(t("Résumé du GPU","GPU summary"),Summary);
                self.check(t("Nombre de processus et de threads","Process and thread counts"),Counts);
                self.y+=6;self.heading(t("Applications regroupées","Grouped apps"));
                self.check(t("Afficher les applications les plus actives","Show the most active apps"),Processes);
                self.combo(t("Nombre d’applications","Number of apps"),ProcessCount,&["3","5","8"],&[3,5,8]);
            }
            3=>{
                self.check(t("Température dans le panneau GPU","Temperature in the GPU panel"),GpuTemp);
                self.check(t("Température dans la barre des tâches","Temperature on the taskbar"),BarTemp);
                self.check(t("Fréquence du GPU","GPU clock speed"),GpuFreq);
                self.y+=8;
                self.combo(t("Ventilateur","Fan speed"),Fan,&[t("Masqué","Hidden"),t("Pourcentage","Percentage"),t("Tours par minute","Revolutions per minute")],&[]);
                self.check(t("Applications les plus actives","Most active apps"),GpuApps);
                self.combo(t("Nombre d’applications","Number of apps"),GpuRows,&["3","5","8"],&[3,5,8]);
            }
            4=>{
                self.combo(t("Interface","Adapter"),Adapter,&[t("Automatique","Automatic"),"Ethernet","Wi-Fi"],&[]);
                self.check(t("IP locale","Local IP"),Lan);
                self.check(t("IP publique","Public IP"),Wan);
                self.check(t("Totaux de l’interface","Adapter totals"),Totals);
                self.check(t("Serveur DNS","DNS server"),Dns);
                self.check(t("Applications avec connexions TCP","Active TCP apps"),NetApps);
                self.combo(t("Nombre d’applications","Number of apps"),NetRows,&["3","5","8"],&[3,5,8]);
                self.combo(t("Graphique","Chart"),GraphStyle,&[t("Miroir","Mirrored"),t("Superposé","Overlaid"),t("Séparé","Separate")],&[]);
                self.hint(t("IP publique via ipify à l’ouverture du panneau.","Public IP via ipify when the panel opens."),1);
            }
            5=>{
                self.check(t("Courbe et pourcentage d’activité","Activity chart and percentage"),Activity);
                self.check(t("Débits en lecture et en écriture","Read and write speeds"),Speed);
                self.combo(t("Graphique","Chart"),DiskStyle,&[t("Miroir","Mirrored"),t("Superposé","Overlaid"),t("Séparé","Separate")],&[]);
                self.check(t("Inclure les lecteurs réseau","Include mapped network drives"),Remote);self.y+=8;self.heading(t("Lecteurs","Drives"));
                if self.drives.is_empty(){self.hint(t("Aucun disque local détecté.","No local disks detected."),2);}
                else{self.list(false,116);}
                self.hint(t("Les lecteurs réseau sont interrogés uniquement à l’ouverture du panneau Disques.",
                    "Network drives are queried only when the Disks panel opens."),2);
            }
            6=>{
                self.heading(t("Me prévenir en cas de dépassement","Notify me above threshold"));
                self.check(t("Charge CPU","CPU load"),AlertCpu);
                self.check(t("Mémoire utilisée","Memory usage"),AlertRam);
                self.check(t("Charge GPU","GPU load"),AlertGpu);
                self.check(t("Espace disque utilisé","Disk space used"),AlertDisk);
                self.check(t("Perte de connexion","Lost connection"),AlertNet);
                self.y+=10;
                let values=vec![60,75,85,90,95,100];
                self.choice(t("Seuil","Threshold"),Threshold,values.iter().map(|&v|p.pct(v as f64)).collect(),values);
                self.combo(t("Durée minimale","Minimum duration"),Duration,&["5 s","10 s","15 s","30 s","1 min"],&[5,10,15,30,60]);
                self.hint(t("Une seule alerte par dépassement prolongé.","One alert per sustained event."),2);
            }
            7=>{
                self.check(t("Température CPU","CPU temperature"),CpuTemp);
                self.check(t("Température GPU","GPU temperature"),GpuTemp);
                self.check(t("Fréquences CPU et GPU","CPU and GPU clock speeds"),SensorClocks);
                self.check(t("Ventilateur GPU","GPU fan"),SensorFan);
                self.hint(t("Un tiret indique une valeur indisponible. Les limites thermiques proviennent de la carte graphique.","A dash means no reading. Thermal limits come from the graphics card."),3);
            }
            8=>{
                self.check(t("Activer la météo et les éphémérides","Enable weather and solar times"),Location);
                self.check(t("Prochaine pluie dans la barre","Next rain on the taskbar"),RainNotice);
                self.check(t("Fixer les coordonnées","Use fixed coordinates"),Manual);
                for (key,label,n) in [(Latitude,t("Latitude","Latitude"),900),(Longitude,t("Longitude","Longitude"),1800)]{
                    self.label(label,212,self.y+5,168,26,Kind::Label);
                    let value=format!("{:.1}",p[key]as f64/10.);
                    let edit=self.add("Edit",&if p.on(Language){value}else{value.replace('.',",")},Kind::Coordinate(key,n),0,392,self.y,self.inner()-180,30,WS_TABSTOP|WS_BORDER|ES_AUTOHSCROLL as u32);
                    wnd(edit,EM_SETLIMITTEXT,9,0);self.y+=40;
                }
                self.hint(t("Sans coordonnées fixes, ipwho.is estime la ville à l’ouverture de Météo ou d’Astronomie. Open-Meteo reçoit la position arrondie au dixième de degré.","Without fixed coordinates, ipwho.is estimates your city when you open Weather or Astronomy. Open-Meteo receives coordinates rounded to one decimal place."),4);
                self.hint(t("Sud et ouest en valeurs négatives. La position fixe reste sur ce PC entre deux ouvertures.","Use negative values for south and west. Fixed coordinates are saved on this computer."),3);
            }
            HELP=>{
                self.heading(t("Indicateurs à réunir","Include these indicators"));
                self.list(true,244);
                self.hint(t("L’ordre reprend celui des indicateurs de la barre. Pour afficher le groupe, coche Vue combinée dans Indicateurs.","The group follows the taskbar order. Select Combined under Indicators to show it."),3);
            }
            ABOUT=>{
                self.icon=icon(px(84,self.dpi));
                let logo=self.add("Static","Tars",Kind::Logo,0,212,80,84,84,3);
                wnd(logo,STM_SETICON,self.icon as usize,0);
                self.label("Tars",316,89,self.inner()-112,34,Kind::Title);
                self.label(&format!("Version {VERSION}"),316,128,self.inner()-112,24,Kind::Hint);
                self.y=190;
                self.heading(t("Surveillance du système","System monitoring"));
                self.hint(t("Charge, mémoire, températures et débits dans la barre des tâches de Windows.",
                    "Load, memory, temperatures and transfer rates on the Windows taskbar."),2);
                self.hint("Windows x64   /   Rust   /   Direct2D   /   DirectWrite",1);
                self.hint(t("Météo — Open-Meteo   /   Ville — ipwho.is","Weather from Open-Meteo   /   City from ipwho.is"),1);
                self.y+=6;self.heading(t("Conception — Nicolas Richard","Designed by Nicolas Richard"));
                self.button("GitHub   /   Spleeen   /   Tars",CONTACT,212,self.y,278);
            }
            _=>{}
        }
    }
}
