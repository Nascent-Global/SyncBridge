const ICONS={
 panel:'<path d="M2.500 4h15v12h-15zM7.500 4v12"/>',
 home:'<path d="M3 9l7-6 7 6v8h-5v-5H8v5H3z"/>',
 link:'<circle cx="10" cy="10" r="7"/><path d="M3 10h14M10 3c-4.500 4-4.500 10 0 14M10 3c4.500 4 4.500 10 0 14"/>',
 search:'<circle cx="8.500" cy="8.500" r="5"/><path d="M12.500 12.500L17 17"/>',
 file:'<path d="M5 2.500h7l3.500 3.500v11.500H5zM12 2.500V6h3.500"/>',
 clipboard:'<path d="M6 4H4v13h12V4h-2M7 2.5h6v3H7z"/>',
 trackpad:'<path d="M4 3l12 5-5 2-2 5z"/><path d="M11.5 11.5L16 16"/>',
 slides:'<path d="M2.5 4h15v9.5h-15zM10 13.500v3.500M6.500 17h7"/>',
 bell:'<path d="M5 14V9a5 5 0 0 1 10 0v5l1.500 1.500h-13zM8.500 17.500h3"/>',
 gear:'<path d="M3 6h9M15 6h2M3 14h2M8 14h9"/><circle cx="13.500" cy="6" r="1.800"/><circle cx="6.500" cy="14" r="1.800"/>',
 plus:'<path d="M10 3v14M3 10h14"/>',chev:'<path d="M5 8l5 5 5-5"/>',
 battery:'<path d="M2 6.500h13.500v7H2zM17.500 9v2"/><path d="M4 8.500h7.500v3H4z" fill="currentColor" stroke="none"/>',
 wifi:'<path d="M2.500 8a11 11 0 0 1 15 0M5.500 11.200a6.500 6.500 0 0 1 9 0"/><circle cx="10" cy="15" r="1.200" fill="currentColor" stroke="none"/>'};
document.querySelectorAll('[data-i]').forEach(e=>e.outerHTML=`<svg class="ico" viewBox="0 0 20 20">${ICONS[e.dataset.i]}</svg>`);
document.querySelectorAll('.phone').forEach(e=>{e.innerHTML=`<div class="screen"><svg viewBox="0 0 100 214" preserveAspectRatio="xMidYMid slice" fill="none" stroke-width="30">
<rect width="100" height="214" fill="#2A1A73"/><path d="M130 88H62L12 138L70 196" stroke="#6242D6"/><path d="M-20 222H52L104 170L46 112" stroke="#B79FFF"/></svg>
<div class="cam"></div><div class="clock">16<br>20</div><div class="date">Friday 12 June</div>${e.innerHTML}</div>`});
document.body.insertAdjacentHTML('beforeend','<div class="lights"><i></i><i></i><i></i></div>');
