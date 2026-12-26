use fake::Fake;
use fake::faker::job::zh_cn::Title;
use fake::faker::lorem::zh_cn::Sentence;
use fake::faker::name::zh_cn::Name;
use gpui_kit::SharedString;

/// 导航页面
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Page {
    Overview,
    Projects,
    Settings,
}

impl Page {
    pub fn name(&self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Projects => "Projects",
            Page::Settings => "Settings",
        }
    }
}

/// 项目筛选条件
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ProjectFilter {
    All,
    Active,
    Completed,
}

impl ProjectFilter {
    pub fn matches(self, project: &ProjectInfo) -> bool {
        match self {
            ProjectFilter::All => true,
            ProjectFilter::Active => !project.completed,
            ProjectFilter::Completed => project.completed,
        }
    }
}

/// 项目信息
#[derive(Debug, Clone)]
pub struct ProjectInfo {
    /// 项目唯一标识
    pub id: usize,
    /// 项目名称
    pub name: SharedString,
    /// 技术栈
    pub stacks: Vec<SharedString>,
    /// 项目描述
    pub desc: SharedString,
    /// 是否已完成
    pub completed: bool,
}

impl ProjectInfo {
    pub fn random(id: usize) -> Self {
        let stacks: Vec<SharedString> = (0..=3).map(|_| Title().fake::<String>().into()).collect();
        let desc: String = Sentence(3..6).fake();

        Self {
            id,
            name: Name().fake::<String>().into(),
            stacks,
            desc: desc.into(),
            completed: false,
        }
    }
}

pub fn init_projects() -> Vec<ProjectInfo> {
    (0..3).map(|idx| ProjectInfo::random(idx + 1)).collect()
}
