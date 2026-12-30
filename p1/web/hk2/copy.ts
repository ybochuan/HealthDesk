export const copy={
  home:['首页','Home'],library:['健康知识库','Health library'],sources:['来源与版本','Sources & versions'],
  search:['搜索指标、术语或别名','Find a measure, term or alias'],back:['返回','Back'],
  title:['浏览知识领域','Explore by topic'],intro:['本地阅读，不保存搜索和浏览记录。','Read offline. Searches and reading history are not saved.'],
  demo:['合成样例','Synthetic fixture'],pending:['待审核','Pending review'],offline:['离线预览','Offline preview'],
  empty:['没有匹配的条目','No matching entries'],results:['搜索结果','Results'],all:['全部分类','All categories'],
  hold:['正文待授权核对，暂不展示。','Text withheld pending rights review.'],
  note:['仅供工程核对，不能用于个人判读。','Engineering preview only. Do not use for personal interpretation.'],
  aliases:['常见别名','Aliases'],unit:['单位','Unit'],reference:['关联来源','Linked sources'],
  rights:['未批准分发','Distribution blocked'],checked:['来源初核','Initial source check'],
  titleOnly:['仅核题名','Title only'],unknown:['待核实','Unverified'],
  withdrawn:['此版本已撤回，内容不可用。','This version has been withdrawn.'],
  error:['条目无法读取，请返回目录重试。','Entry unavailable. Return to the list and try again.'],
  font:['调整正文字号','Change text size'],theme:['切换明暗主题','Switch theme'],
  toc:['本文目录','On this page'],
  featured:['常用指标','Selected measures'],planned:['内容筹备中','In preparation'],
  clear:['清除搜索','Clear search'],
  count:['项指标','measures'],
  allSources:['全部来源','All sources'],allStates:['全部审核状态','All review states'],
  allTypes:['全部类型','All types'],metric:['指标','Measure'],faq:['问答','FAQ'],
  rightsHold:['权利待核','Rights pending'],
  draft:['原链接来自征求意见稿，待核正式版本。','Consultation draft. Published edition pending verification.'],
  referenceBrief:['仅供健康科普与资料查阅参考，不替代专业医疗意见。','For general health education and reference only; does not replace professional medical advice.'],
  referenceFull:['本知识库仅供健康科普与资料查阅参考，不作为权威医学结论、诊断或治疗依据，不能替代专业医疗意见。如对健康状况、检查结果或内容有疑问，请咨询合格的专业人员或医疗机构。','This library is for general health education and reference only. It is not an authoritative medical conclusion, a diagnosis, or a basis for treatment, and it does not replace professional medical advice. If you have questions about your health, test results, or the content, consult a qualified health professional or healthcare institution.'],
  originalDateUnknown:['原始日期待核实','Original date not yet verified'],
  checkDateUnknown:['核查日期待核实','Check date not yet verified'],
  sourceUnverified:['来源待核实','Source not yet verified'],
  sourceMissing:['来源待核实（暂无关联来源）','Source not yet verified (no linked source)'],
  sourceVersion:['资料版本','Reference version'],
  scope:['关联来源仅供核对，逐段出处与许可仍待审核。','Source links are provisional. Section citations and permissions are pending.']
} as const

// The frozen HK2/V1 source projection contains a version string, not verified original
// or check dates. Do not infer dates, page-date absence, or source verification from it.
export function sourceNotice(stage:unknown,lang:'zh'|'en'){
  const i=lang==='zh'?0:1
  return {originalDate:copy.originalDateUnknown[i],checkDate:copy.checkDateUnknown[i],
    stage:copy[stage==='initial'?'checked':stage==='title-only'?'titleOnly':'sourceUnverified'][i]}
}
