// Desktop smoke helpers: drive the real, visible SettingsCenter, never native test bypasses.
const by=(p,id)=>p.locator('[data-test="'+id+'"]')
async function category(p,id){
 await by(p,'settings-center').waitFor()
 const mobile=by(p,'sc-mobile-category')
 if(await mobile.isVisible())await mobile.selectOption(id)
 else await by(p,'sc-nav-'+id).click()
 await by(p,'sc-section-'+id).waitFor()
}
async function openSettings(p,id='general'){
 const target=by(p,'workspace-settings')
 // Member entry/restore may still be applying native window chrome. Wait for
 // either real visible action before deciding which responsive path to use.
 await p.locator('[data-test="workspace-settings"]:visible,[data-test="chrome-more"]:visible').first().waitFor({state:'visible'})
 if(!await target.isVisible())await by(p,'chrome-more').click()
 await target.click()
 await category(p,id)
}
async function appearance(p,lang,theme,returnSection){
 await category(p,'general')
 await by(p,'sc-language').selectOption(lang)
 await category(p,'appearance')
 await by(p,'sc-theme-preview-'+theme).click()
 await p.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
 if(returnSection)await category(p,returnSection)
}
async function closeSettings(p){
 await by(p,'sc-back').click()
 await by(p,'settings-center').waitFor({state:'detached'})
}
module.exports={category,openSettings,appearance,closeSettings}
