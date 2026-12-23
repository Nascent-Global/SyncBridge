"""Writes the desktop mockup pages. Edit the screens here, then run: python3 build.py"""
import os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
I=lambda n:f'<i data-i="{n}"></i>'
SW=lambda on:f'<div class="sw {"on" if on else ""}"><i></i></div>'
SEG=lambda *t:'<div class="seg">'+''.join(f'<span class="{"" if i else "sel"}">{x}</span>' for i,x in enumerate(t))+'</div>'
PIC='<svg viewBox="0 0 36 36"><rect width="36" height="36" fill="#F2B98C"/><circle cx="24" cy="13" r="5" fill="#FFF1D6"/><path d="M0 23l10-8 9 8 7-5 10 8v10H0z" fill="#7A4B6B"/></svg>'
PIC2='<svg viewBox="0 0 36 36"><rect width="36" height="36" fill="#8EC5D6"/><path d="M0 22h36v14H0z" fill="#2F7086"/><path d="M8 24V12l10-5 10 5v12z" fill="#F6EBDD"/><path d="M16 24v-7h5v7z" fill="#B5583B"/></svg>'
TH=lambda x:f'<div class="th">{x}</div>'
NAV=[('file','Files','64%'),('clipboard','Clipboard',''),('bell','Notifications','3'),('trackpad','Trackpad',''),('slides','Slides','')]

def shell(name,sel,body,theme='light',mini=False,phone='',live=''):
    rows=''
    for i,t,n in NAV:
        if t==live: n='On'
        dot=f'<span class="dot">{n}</span>' if n and n!='On' and n!='64%' else ''
        if n=='64%': dot='<span class="run"><i></i></span>'
        rows+=f'<div class="n1 {"sel" if t==sel else ""}">{I(i)}<em>{t}</em><small>{n}</small>{dot}</div>'
    open(name+'.html','w').write(f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>{sel}</title><link rel="stylesheet" href="shared.css"><link rel="stylesheet" href="shell.css"><body class="{theme} {"mini" if mini else "wide"}">
<div class="phone">{phone}</div><div class="abs colbar"><div><b>Maya’s phone</b><span>Google Pixel 9</span></div></div>
<div class="abs dev n">Maya’s phone{I('chev')}</div><div class="abs dev m">Google Pixel 9</div>
<div class="abs st"><span class="w">{I('wifi')}Connected</span><span>{I('battery')}82%</span></div>
<div class="abs nav">{rows}</div><div class="abs nav end"><div class="n1">{I('gear')}<em>Settings</em></div></div>
<main class="pane">{body}</main><script src="shared.js"></script></body></html>''')

BAR=lambda t,*x:f'<div class="bar">{I("panel")}<h1>{t}</h1>{"".join(x)}</div>'

def fr(th,n,w,s,t,c=''): return f'<div class="fr {c}">{TH(th)}<b class="el">{n}</b><span class="t2">{w}</span><span class="t2">{s}</span><span class="t2">{t}</span></div>'
files=BAR('Files',SEG('All','Sent','Received'),'<span class="b go">Choose files…</span>')+f'''<div class="grow">
<div class="fr now">{TH(PIC)}<div><b>Lisbon trip.mov</b><div class="pg" style="margin-top:7px"><i></i></div></div><span class="t2">12 seconds left</span><span class="t2">1.2 GB</span><span class="b" style="justify-self:end">Cancel</span></div>
<div class="fr hd"><span></span><span>Name</span><span>Direction</span><span>Size</span><span>When</span></div>
{fr(PIC2,'14 photos','From phone','38 MB','15:31')}{fr(I('file'),'Rental agreement.pdf','From phone','1.4 MB','13:02','h')}{fr(I('file'),'Boarding pass.pdf','To phone','212 KB','Thu')}{fr(I('slides'),'Spring review.key','To phone','24 MB','Thu')}{fr(PIC,'Miradouro.jpg','From phone','4.1 MB','Wed')}{fr(I('file'),'Packing list.txt','To phone','2 KB','Wed')}{fr(I('file'),'Travel insurance.pdf','From phone','640 KB','Tue')}
</div><div class="foot">{I('plus')}Drop files anywhere in the window to send them</div>'''

def li(th,a,b,t,sel=0): return f'<div class="li {"sel" if sel else ""}">{TH(th)}<div class="grow"><b class="el">{a}</b><small class="el">{b}</small></div><span>{t}</span></div>'
clip=BAR('Clipboard',f'<div class="lab">Sync as you copy{SW(1)}</div>','<span class="b">Clear all</span>')+f'''<div class="body"><div class="lst">
{li(I('clipboard'),'Rua da Bica 14','From phone','15:58',1)}{li(I('link'),'museu.example/visit','From this computer','11:46')}{li(I('clipboard'),'Table for eight, Friday','From phone','10:20')}{li(PIC,'Image','From phone','09:51')}{li(I('clipboard'),'Flight lands 15:55','From this computer','09:12')}</div>
<div class="grow dt"><h2>Rua da Bica 14, 2nd floor<br>1200-054 Lisboa<br>Ring the bell marked Costa</h2><div class="acts"><span class="b go">Copy</span><span class="b">Remove</span></div>
<p class="t2" style="margin-top:auto">Copied on your phone at 15:58. Items are forgotten when you quit SyncBridge.</p></div></div>'''

def ap(l,n,on): return f'<div class="o">{n}{SW(on)}</div>'
noti=BAR('Notifications',f'<div class="lab">Show on this computer{SW(1)}</div>','<span class="b">Mute for an hour</span>')+f'''<div class="body"><div class="grow" style="padding:6px">
{li('I','Ines','Landed! Can you send the photos?','16:12',1)}{li('J','Jonas','Table’s booked for eight','15:40')}{li(I('bell'),'Calendar','Pick up the car at 17:30','15:30')}{li('B','Bank','Card payment of €24.60','13:08')}{li('I','Ines','Boarding now, see you soon','12:51')}{li(I('bell'),'Weather','Rain expected after 21:00','08:00')}</div>
<div style="width:236px;border-left:1px solid var(--line);padding:16px 18px;flex:none"><h3>Apps on your phone</h3>{ap('','Messages',1)}{ap('','Calendar',1)}{ap('','Bank',1)}{ap('','Weather',1)}{ap('','Games',0)}{ap('','Shopping',0)}</div></div>'''

O=lambda t,s,c:f'<div class="o"><div>{t}{f"<small>{s}</small>" if s else ""}</div>{c}</div>'
track=BAR('Trackpad')+f'''<div class="wrap"><div class="live">{I('trackpad')}<div><b>Your phone is controlling this computer</b>Press Esc twice to stop from the keyboard</div><span class="b">Stop</span></div>
<h3>Pointer</h3>{O('Speed','','<div class="sl"><i></i></div>')}{O('Tap to click','',SW(1))}<div class="o" style="border:0">Natural scrolling{SW(1)}</div><div class="gap"></div>
<h3>Allowed from this phone</h3>{O('Typing','Use the phone’s keyboard on this computer',SW(1))}{O('Media and volume keys','',SW(1))}{O('Start without asking','This computer won’t ask you to approve each time',SW(0))}</div>'''
PAD='<div class="padmode"><svg viewBox="0 0 100 214" fill="none"><rect x="8" y="24" width="84" height="150" rx="8" stroke="#4A5260"/><path d="M26 132C40 84 58 128 70 74" stroke="#9B7BFF" stroke-width="2" stroke-dasharray=".5 5" stroke-linecap="round"/><circle cx="70" cy="74" r="10" fill="#9B7BFF" opacity=".3"/><circle cx="70" cy="74" r="5" fill="#9B7BFF"/><rect x="8" y="182" width="40" height="20" rx="5" fill="#3A414C"/><rect x="52" y="182" width="40" height="20" rx="5" fill="#3A414C"/></svg></div>'

def pt(n,inner,sel=0): return f'<div class="pt {"sel" if sel else ""}"><div><svg viewBox="0 0 220 104" preserveAspectRatio="xMidYMid slice"><g fill="var(--track)"><rect x="34" y="24" width="96" height="9" rx="2"/><rect x="34" y="44" width="150" height="6" rx="2"/><rect x="34" y="58" width="134" height="6" rx="2"/><rect x="34" y="72" width="146" height="6" rx="2"/></g>{inner}</svg></div><p>{n}</p></div>'
slides=BAR('Slides','<span class="b go">Start slide remote</span>')+f'''<div class="wrap"><p class="t2" style="margin-bottom:18px">Open your presentation, then change slides and point at things from your phone.</p>
<h3>Pointer on screen</h3><div class="pts">{pt('Dot','<circle cx="142" cy="61" r="7" fill="var(--acc)"/>',1)}{pt('Spotlight','<path fill-rule="evenodd" d="M0 0h220v104H0zM142 33a28 28 0 1 0 .1 0z" fill="#0B0D10" opacity=".55"/>')}{pt('Underline','<path d="M34 69h118" stroke="var(--acc)" stroke-width="4"/>')}</div>
<h3>On your phone</h3>{O('Talk length','Counts down while you present',SEG('20 min','30 min','45 min'))}{O('Vibrate when 5 minutes are left','',SW(1))}{O('Change slides with volume buttons','',SW(1))}{O('Hide notifications while presenting','',SW(1))}</div>'''

if __name__=='__main__':
    shell('files-expanded','Files',files)
    shell('files-collapsed','Files',files,mini=True)
    shell('files-collapsed-dark','Files',files,'dark',True)
    shell('clipboard','Clipboard',clip)
    shell('notifications','Notifications',noti,mini=True)
    shell('trackpad','Trackpad',track,phone=PAD,live='Trackpad')
    shell('slides','Slides',slides,mini=True)
