#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DependencyType {
    AgentChange,
    ConfigChange,
}
