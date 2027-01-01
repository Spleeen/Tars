// Tars - Contenu bilingue des réglages - 01/01/2027 - Nicolas Richard
const SS_OWNERDRAW:u32=0x000d;
impl Dialog{
    fn form(&mut self){
        let p=self.draft;let t=|a,b|p.t(a,b);
        match self.page{
            0=>{
                let login=self.add("Button",t("Lancer à l’ouverture de session","Start at sign-in"),Kind::Login,STARTUP,208,self.y,self.inner()+4,32,WS_TABSTOP|BS_AUTOCHECKBOX as u32);
                wnd(login,BM_SETCHECK,self.login as usize,0);
                if !self.testing&&!install::installed(){unsafe{EnableWindow(login,0);}}
                self.y+=44;
                self.combo(t("Langue","Language"),Language,&["Français","English"],&[]);
                self.combo(t("Apparence","Appearance"),Appearance,&[t("Suivre le système","Use system setting"),t("Suivre la barre des tâches","Match the taskbar"),t("Clair","Light"),t("Sombre","Dark")],&[0,3,1,2]);
                self.combo(t("Actualisation","Update interval"),Seconds,&["1 s","2 s","5 s","10 s"],&[1,2,5,10]);
                self.combo(t("Couleur d’accentuation","Accent color"),Accent,&[t("Bleu","Blue"),t("Violet","Purple"),t("Turquoise","Teal"),"Orange",t("Monochrome","Monochrome"),t("Vert","Green"),t("Accent Windows","Windows accent")],&[]);
                self.y+=7;
                self.check(t("Ralentir les relevés en arrière-plan","Sample less often when idle"),Adaptive);
                self.check(t("Afficher les seuils en vert, orange et rouge","Use green, orange and red for thresholds"),Thresholds);
                self.check(t("Infobulles et détails au survol","Tooltips and chart details on hover"),Tooltips);


                
            }
            1=>{
                self.combo(t("Présentation","Taskbar style"),Mode,&[t("Chiffres et courbes","Numbers and charts"),"Compact",t("Courbes","Charts"),t("Combiné","Combined")],&[]);
                self.list(true,234);
                self.button(t("Monter","Move up"),UP,212,self.y,96);
                self.button(t("Descendre","Move down"),DOWN,316,self.y,110);
                self.button(t("Ancrer à droite","Dock right"),RESTORE,self.width-186,self.y,162);
                self.y+=42;
                self.check(t("Afficher les pourcentages","Show percentages"),Percent);
                self.hint(t("Glisse pour réordonner. Maj + glisser déplace le groupe.",
                    "Drag to reorder. Shift + drag moves the group."),1);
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
                let rows=p.rules.iter().enumerate().filter(|(_,r)|r.valid()).collect::<Vec<_>>();
                let n=rows.len();
                if !self.editing{
                    self.button(t("Tester","Test"),TEST_ALERT,self.width-326,23,74);
                    self.button(t("Notifications Windows","Windows notifications"),NOTIFICATIONS,self.width-244,23,176);
                    if n<MAX_RULES{self.button(t("Ajouter une alerte","Add an alert"),RULE_NEW,self.width-58,23,34);}
                    if self.first_rule>=n{self.first_rule=0;}
                    let first=self.first_rule;
                    for &(i,rule) in rows.iter().skip(first).take(6){self.alert_row(*rule,RULE_FIRST+i as i32,false);}
                    if n>0{self.y+=5;}
                    if n==0{
                        self.add("Static",t("Glisse un modèle ici ou utilise +","Drag a preset here or use +"),Kind::DropZone,RULE_DROP,212,self.y,self.inner(),56,SS_OWNERDRAW);
                        self.y+=58;
                    }
                    if n>6{
                        if first>0{self.button(t("Précédent","Previous"),RULE_PREV,self.width-136,self.y,112);}
                        if first+6<n{self.button(t("Suivant","Next"),RULE_NEXT,self.width-136,self.y,112);}
                    }else if n<6{
                        let presets=SUGGESTIONS.iter().enumerate().filter(|(_,rule)|!rows.iter().any(|(_,v)|v.metric==rule.metric));
                        if presets.clone().next().is_some(){
                            self.y+=14;self.heading(t("Modèles","Presets"));
                            for(i,&rule)in presets.take(6-n){self.alert_row(rule,RULE_PRESET+i as i32,true);}
                        }
                    }
                    if n>0{
                        self.add("Static",t("Déposer ici pour retirer","Drop here to remove"),Kind::DropZone,BIN,212,self.height-104,self.inner(),36,SS_OWNERDRAW);
                    }
                    return;
                }
                self.y=(self.height-if p[RuleMetric]==5{158}else{202})/2;
                self.add("Static",if p[RuleSlot]==0{t("Nouvelle alerte","New alert")}else{t("Modifier l’alerte","Edit alert")},Kind::Title,0,212,self.y,self.inner(),42,0x2081);
                self.y+=62;
                self.combo(t("Mesure","Metric"),RuleMetric,&["CPU",p.name(RAM),"GPU",t("Espace disque utilisé","Disk space used"),t("Perte de connexion","Connection lost")],&[1,2,3,4,5]);
                if p[RuleMetric]!=5{
                    let values:Vec<_>=(1..=100).collect();
                    self.choice(t("Seuil","Threshold"),Threshold,values.iter().map(|&v|p.pct(v as f64)).collect(),values);
                }
                let mut times=vec![1,3,5,10,15,20,30,45,60,120,300,600];times.push(p[Duration]);times.sort_unstable();times.dedup();
                self.choice(t("Durée minimale","Minimum duration"),Duration,times.iter().map(|&n|if n%60==0{format!("{} min",n/60)}else{format!("{n} s")}).collect(),times);
                self.button(t("Retour","Back"),RULE_BACK,self.width-254,self.height-54,100);
                self.button(if p[RuleSlot]==0{t("Ajouter","Add")}else{t("Modifier","Update")},RULE_SAVE,self.width-144,self.height-54,120);
                if p[RuleSlot]!=0{self.button(t("Supprimer","Delete"),RULE_REMOVE,212,self.height-54,115);}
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
                let dw=self.inner()-424;
                for (idx,key,title,x,width) in [(0,RainNotice,t("Pluie et neige","Rain and snow"),208,167),(1,ShowWind,t("Vent et rafales","Wind and gusts"),375,168),(2,ShowUv,"UV",543,90)]{
                    let b=self.add("Button",title,Kind::Check(key),0,x+dw*idx/3,self.y,width+dw/3,30,WS_TABSTOP|BS_AUTOCHECKBOX as u32);
                    wnd(b,BM_SETCHECK,p.on(key)as usize,0);
                }
                self.y+=38;
                let b=self.add("Button",t("Fixer les coordonnées","Use fixed coordinates"),Kind::Check(Manual),0,208,self.y,221,34,WS_TABSTOP|BS_AUTOCHECKBOX as u32);
                wnd(b,BM_SETCHECK,p.on(Manual)as usize,0);
                self.button("",LOCATION_LINK,434,self.y,self.inner()-222);
                self.y+=40;
                self.coordinates();
                self.label(t("Villes favorites","Favorite cities"),212,self.y,138,34,Kind::Heading);
                if p.places().count()<5{
                    let input=self.city_input.clone();
                    let b=self.add("Edit",&input,Kind::Cities,CITY_EDIT,357,self.y+7,self.inner()-198,20,WS_TABSTOP|ES_AUTOHSCROLL as u32);
                    theme(b,self.paint.c.dark);wnd(b,EM_SETLIMITTEXT,64,0);
                    self.button(t("Ajouter la ville","Add city"),CITY_ADD,self.width-58,self.y,34);
                }
                self.y+=41;
                for (i,name) in p.places().enumerate(){
                    self.add("Button",name,Kind::City,CITY_FIRST+i as i32,212,self.y,self.inner()-38,32,WS_TABSTOP|BS_OWNERDRAW as u32);
                    self.add("Button",t("Retirer la ville","Remove city"),Kind::Button,CITY_REMOVE+i as i32,self.width-56,self.y,32,32,WS_TABSTOP|BS_OWNERDRAW as u32);
                    self.y+=36;
                }
                self.label(t("Prévisions Open-Meteo","Forecast by Open-Meteo"),212,self.height-91,self.inner(),23,Kind::Hint);
                self.weather_fields();
                if !self.testing&&crate::online::automatic(&p)&&self.position.is_none()&&!self.located{post(self.hwnd,LOCATE,0,0);}
            }
            MEMORY_PAGE=>{
                self.heading(t("Mémoire vive","Memory"));
                self.check(t("Applications regroupées","Grouped apps"),Processes);
                self.combo(t("Nombre d’applications","Number of apps"),ProcessCount,&["3","5","8"],&[3,5,8]);
                self.hint(t("Ce classement est commun aux panneaux CPU, mémoire et disques.","CPU, memory and disk panels share these ranking settings."),2);
            }
            HELP=>{
                self.heading(t("Indicateurs à réunir","Include these indicators"));
                self.list(true,244);
                self.hint(t("L’ordre reprend celui des indicateurs de la barre. Pour afficher le groupe, coche Vue combinée dans Indicateurs.","The group follows the taskbar order. Select Combined under Indicators to show it."),3);
            }
            ABOUT=>{
                self.icon=icon(px(76,self.dpi));
                let logo=self.add("Static","Tars",Kind::Logo,0,212+(self.inner()-76)/2,26,76,76,3);
                wnd(logo,STM_SETICON,self.icon as usize,0);
                self.add("Static","Tars",Kind::Title,0,212,111,self.inner(),34,0x2081);
                self.add("Static",&format!("Version {VERSION}   -   {}",t("Windows 64 bits","64-bit Windows")),Kind::Hint,0,212,148,self.inner(),22,0x2081);
                self.add("Static",t("Technologies et conception","Technology and design"),Kind::Details,0,212,189,self.inner(),216,SS_OWNERDRAW);
                self.button("GitHub   ↗",CONTACT,212,417,self.inner());
            }
            _=>{}
        }
    }
}
