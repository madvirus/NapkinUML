//! Project, diagram, shape and connector data. Saved as JSON.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DiagramKind {
    Class,
    Component,
    Deployment,
    UseCase,
    Sequence,
    StateMachine,
    Activity,
    Object,
    Package,
    Erd,
    Network,
    MindMap,
    Timeline,
    Relationship,
    /// A swimlane roadmap: lanes across time columns holding work items coloured by status.
    Roadmap,
}

impl DiagramKind {
    pub const ALL: [DiagramKind; 15] = [
        DiagramKind::Class,
        DiagramKind::Component,
        DiagramKind::Deployment,
        DiagramKind::UseCase,
        DiagramKind::Sequence,
        DiagramKind::StateMachine,
        DiagramKind::Activity,
        DiagramKind::Object,
        DiagramKind::Package,
        DiagramKind::Erd,
        DiagramKind::Network,
        DiagramKind::MindMap,
        DiagramKind::Timeline,
        DiagramKind::Relationship,
        DiagramKind::Roadmap,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DiagramKind::Class => "Class Diagram",
            DiagramKind::Component => "Component Diagram",
            DiagramKind::Deployment => "Deployment Diagram",
            DiagramKind::UseCase => "Use Case Diagram",
            DiagramKind::Sequence => "Sequence Diagram",
            DiagramKind::StateMachine => "State Machine Diagram",
            DiagramKind::Activity => "Activity Diagram",
            DiagramKind::Object => "Object Diagram",
            DiagramKind::Package => "Package Diagram",
            DiagramKind::Erd => "Entity Relationship Diagram",
            DiagramKind::Network => "Network Diagram",
            DiagramKind::MindMap => "Mind Map Diagram",
            DiagramKind::Timeline => "Timeline Diagram",
            DiagramKind::Relationship => "Relationship Diagram",
            DiagramKind::Roadmap => "Swimlane Roadmap",
        }
    }

    /// Short description shown in the New Diagram dialog.
    pub fn description(self) -> &'static str {
        match self {
            DiagramKind::Class => "Shows the classes of a system, their attributes, operations and the relationships between them.",
            DiagramKind::Component => "Shows how components are wired together to form larger components or software systems.",
            DiagramKind::Deployment => "Shows the hardware nodes and the software artifacts deployed on them.",
            DiagramKind::UseCase => "Shows the actors of a system and the use cases they take part in.",
            DiagramKind::Sequence => "Shows how objects interact over time by exchanging messages along lifelines.",
            DiagramKind::StateMachine => "Shows the states of an object and the transitions between them.",
            DiagramKind::Activity => "Shows a flow of actions, decisions and parallel paths, optionally in swimlanes.",
            DiagramKind::Object => "Shows instances of classes and the links between them at one moment.",
            DiagramKind::Package => "Shows packages and the dependencies, imports and merges between them.",
            DiagramKind::Erd => "Shows database tables, their columns and the relationships between them.",
            DiagramKind::Network => "Shows network devices (routers, switches, firewalls, servers, PCs, phones...), the network zones they sit in and how they are connected. A name may take several lines: Shift+Enter breaks the line.",
            DiagramKind::Timeline => "Shows events along a time axis, drawn across or down the page. The axis takes its tick labels one per line (an empty line is a tick without a label, so Jan 2021, Jul 2021... or anything else), its direction and its look (a line with ticks, a band or a row of chevrons). Each event is a label whose line drops to the axis at the place it stands over, ending in a flag, a dot, a pin, a milestone diamond on the axis or nothing; drag an event along the axis to move it, or away from it to lengthen its line. Names may take several lines (Shift+Enter).",
            DiagramKind::Relationship => "Shows people, places or things and how they are related: a family tree, the cast of a story, or the suspects and witnesses of a case. Nodes are rounded boxes, boxes or circles (switch in the Properties pane), and any node can show a picture (Properties > Choose Picture...; the name then goes below it). Lines between them are plain, dashed, arrows, dashed arrows or two-way arrows, with a label. A Group is a labelled area that holds nodes and moves with them. Names may take several lines (Shift+Enter).",
            DiagramKind::Roadmap => "Shows planned work over time: a board of time columns (months, quarters... typed one per line in its properties) and horizontal lanes, one per area of work, each named in a box at the right end. Work items are bars placed in a lane across the columns they take; each has a status (in progress, planned, unclear, at risk or done) that gives its colour, explained by a legend. Drag the line between two lanes to change their heights, double-click a lane's name to rename it, and add or remove lanes in the board's properties. A Group collects items set aside (candidates, ideas); a Text shows a note or the version. Names may take several lines (Shift+Enter).",
            DiagramKind::MindMap => "Shows one central topic with the ideas that branch out of it, and their sub-ideas. Right-click a topic (or use the Properties pane) to put markers on it: a colour tag, a priority, task progress and symbols. Select a topic and press Tab to add a sub-topic, Enter to add a sibling topic (or click Add Sub-topic / Add Topic at the bottom of the palette, or in the topic's right-click menu). The central topic picks the structure (mind map, logic chart or org chart); topics are placed automatically, and a dragged topic joins the topic it is dropped next to. The small circle beside a topic (or Ctrl+/) folds and unfolds its sub-topics. While typing a topic's name, Shift+Enter starts a new line. A topic's shape (capsule, rounded box or underline), border colour and border line (solid, dashed or none) are set in its properties.",
        }
    }

    /// The New Diagram dialog's description in Korean.
    pub fn description_ko(self) -> &'static str {
        match self {
            DiagramKind::Class => "시스템의 클래스와 그 속성, 오퍼레이션, 그리고 클래스 사이의 관계를 보여줍니다.",
            DiagramKind::Component => "컴포넌트들이 어떻게 연결되어 더 큰 컴포넌트나 소프트웨어 시스템을 이루는지 보여줍니다.",
            DiagramKind::Deployment => "하드웨어 노드와 그 위에 배치된 소프트웨어 아티팩트를 보여줍니다.",
            DiagramKind::UseCase => "시스템의 액터와 액터가 참여하는 Use Case를 보여줍니다.",
            DiagramKind::Sequence => "객체들이 라이프라인을 따라 메시지를 주고받으며 시간 순서대로 상호작용하는 모습을 보여줍니다.",
            DiagramKind::StateMachine => "객체의 상태와 상태 사이의 전이를 보여줍니다.",
            DiagramKind::Activity => "액션, 분기, 병렬 흐름으로 이루어진 작업의 흐름을 보여줍니다. 스윔레인으로 나눌 수도 있습니다.",
            DiagramKind::Object => "어느 한 시점의 클래스 인스턴스와 인스턴스 사이의 링크를 보여줍니다.",
            DiagramKind::Package => "패키지와 패키지 사이의 의존, 임포트, 병합 관계를 보여줍니다.",
            DiagramKind::Erd => "데이터베이스 테이블과 그 컬럼, 그리고 테이블 사이의 관계를 보여줍니다.",
            DiagramKind::Network => "네트워크 장비(라우터, 스위치, 방화벽, 서버, PC, 전화기 등)와 장비가 속한 네트워크 영역, 그리고 장비 사이의 연결을 보여줍니다. 이름은 여러 줄로 쓸 수 있습니다(Shift+Enter로 줄바꿈).",
            DiagramKind::Timeline => "시간축을 따라 사건을 보여주며, 축은 가로 또는 세로로 그립니다. 축의 눈금 이름은 한 줄에 하나씩 입력합니다(빈 줄은 이름 없는 눈금이 되므로 2021년 1월, 2021년 7월… 무엇이든 쓸 수 있습니다). 축의 방향과 모양(눈금이 있는 선, 띠, 화살표 블록)도 고를 수 있습니다. 각 Event는 이름표이고, 이름표에서 내려온 선이 축의 해당 위치에 닿으며 끝에 깃발, 점, 핀, 마일스톤 마름모를 표시하거나 아무것도 표시하지 않습니다. Event를 축을 따라 끌면 위치가 바뀌고, 축에서 멀어지게 끌면 선이 길어집니다. 이름은 여러 줄로 쓸 수 있습니다(Shift+Enter).",
            DiagramKind::Relationship => "사람, 장소, 사물과 그 사이의 관계를 보여줍니다. 가계도, 이야기의 등장인물, 사건의 용의자와 목격자 관계 등에 씁니다. 노드는 둥근 사각형, 사각형, 원 중에서 고를 수 있고(프로퍼티 창에서 변경), 어느 노드에나 그림을 넣을 수 있습니다(프로퍼티 > 그림 선택...; 그러면 이름은 그림 아래로 갑니다). 노드 사이의 선은 실선, 점선, 화살표, 점선 화살표, 양방향 화살표이며 이름을 붙일 수 있습니다. 그룹은 라벨이 붙은 영역으로, 안에 든 노드를 함께 옮깁니다. 이름은 여러 줄로 쓸 수 있습니다(Shift+Enter).",
            DiagramKind::Roadmap => "시간에 따른 업무 계획을 보여줍니다. 보드는 시간 컬럼(월, 분기 등, 프로퍼티에 한 줄에 하나씩 입력)과 업무 영역별 가로 레인으로 이루어지고, 각 레인의 이름은 오른쪽 끝의 상자에 표시됩니다. 업무 항목은 레인 안에서 차지하는 컬럼만큼 놓는 막대이며, 상태(진행중, 예정, 모호, 위험, 완료)에 따라 색이 정해지고 범례가 이를 설명합니다. 레인 사이의 선을 끌면 높이가 바뀌고, 레인 이름을 더블클릭하면 이름을 바꿀 수 있으며, 레인 추가/삭제는 보드의 프로퍼티에서 합니다. 그룹은 따로 모아 둘 항목(후보군, 아이디어 등)을 담고, 텍스트로 메모나 버전을 표시할 수 있습니다. 이름은 여러 줄로 쓸 수 있습니다(Shift+Enter).",
            DiagramKind::MindMap => "하나의 중심 토픽과 거기서 뻗어 나간 생각, 그리고 그 하위 생각들을 보여줍니다. 토픽을 오른쪽 클릭하거나 프로퍼티 창에서 색 태그, 우선순위, 작업 진행률, 기호 같은 마커를 붙일 수 있습니다. 토픽을 선택하고 Tab을 누르면 하위 토픽이, Enter를 누르면 같은 수준의 토픽이 추가됩니다(팔레트 아래쪽이나 토픽의 오른쪽 클릭 메뉴의 하위 토픽 추가 / 토픽 추가로도 할 수 있습니다). 구조(마인드맵, 논리 흐름도, 조직도)는 중심 토픽에서 고르며, 토픽은 자동으로 배치되고 끌어다 놓은 토픽은 가까운 토픽 아래로 들어갑니다. 토픽 옆의 작은 원(또는 Ctrl+/)으로 하위 토픽을 접고 펼칩니다. 토픽 이름을 입력하는 중에 Shift+Enter를 누르면 줄이 바뀝니다. 토픽의 모양(캡슐, 둥근 사각형, 밑줄), 테두리 색, 테두리 선(실선, 점선, 없음)은 프로퍼티에서 정합니다.",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ShapeKind {
    // structural
    Class,
    Interface,
    Enumeration,
    Package,
    Subsystem,
    Note,
    /// Free text shown on the diagram: no border, line breaks kept (all diagrams).
    Text,
    Constraint,
    Collaboration,
    // component / deployment
    Component,
    Port,
    ProvidedInterface,
    RequiredInterface,
    Node,
    Device,
    ExecutionEnvironment,
    Artifact,
    DeploymentSpecification,
    Instance,
    // use case
    Actor,
    UseCase,
    System,
    // sequence
    Lifeline,
    ActorLifeline,
    AltFragment,
    LoopFragment,
    // state machine
    State,
    Initial,
    Final,
    Choice,
    Junction,
    Fork,
    Join,
    ShallowHistory,
    DeepHistory,
    EntryPoint,
    ExitPoint,
    Terminate,
    // activity
    Action,
    ActivityFinal,
    FlowFinal,
    Decision,
    Merge,
    ObjectNode,
    SendSignal,
    AcceptEvent,
    AcceptTimeEvent,
    VerticalSwimlane,
    HorizontalSwimlane,
    // ERD
    Entity,
    DbView,
    // network
    Router,
    Switch,
    Hub,
    Server,
    Firewall,
    WebFirewall,
    Ids,
    LoadBalancer,
    Pc,
    Laptop,
    Phone,
    Tablet,
    Printer,
    AccessPoint,
    IpCamera,
    Storage,
    Database,
    Person,
    Cloud,
    NetworkZone,
    /// The idea a mind map grows from (drawn as a pill).
    CentralTopic,
    /// An idea branching off the central topic or another topic.
    Topic,
    /// A timeline's time axis (`Shape::timeline` holds its period and look).
    TimeAxis,
    /// A label on a timeline whose line drops to the axis at its time.
    TimeEvent,
    /// A circle on a timeline's axis with its name inside.
    TimeMilestone,
    /// A relationship diagram's nodes: a rounded box, a box or a circle, with a name and
    /// optionally a picture (`Shape::image`, the name then goes below).
    RelRounded,
    RelBox,
    RelCircle,
    /// A relationship diagram's group: a labelled area holding nodes.
    RelGroup,
    /// A swimlane roadmap's board: time columns (`attributes`, one label each) across
    /// horizontal lanes (`partitions`), each lane named in a box in the right-hand column.
    RoadmapBoard,
    /// A work item on a roadmap: a bar whose fill is its status (`ROAD_STATUSES`).
    RoadmapItem,
    /// A labelled area on a roadmap holding items set aside (candidates, ideas).
    RoadmapGroup,
    /// The key to the roadmap statuses: a chip per status, labelled by `attributes`.
    RoadmapLegend,
}

impl ShapeKind {
    /// Default size of a new shape (diagram units = pixels at 100%).
    pub fn default_size(self) -> (f32, f32) {
        use ShapeKind::*;
        match self {
            Class | Interface | Enumeration => (130.0, 80.0),
            Package | Subsystem => (160.0, 110.0),
            Note => (150.0, 60.0),
            Text => (120.0, 30.0),
            Constraint => (140.0, 40.0),
            Collaboration => (130.0, 60.0),
            Component => (150.0, 70.0),
            Port => (16.0, 16.0),
            ProvidedInterface => (24.0, 24.0),
            RequiredInterface => (36.0, 36.0),
            Node | Device | ExecutionEnvironment => (190.0, 130.0),
            Artifact | DeploymentSpecification => (140.0, 60.0),
            Instance => (140.0, 60.0),
            Actor => (40.0, 80.0),
            UseCase => (140.0, 60.0),
            System => (320.0, 380.0),
            Lifeline | ActorLifeline => (110.0, 420.0),
            AltFragment | LoopFragment => (320.0, 160.0),
            State => (120.0, 60.0),
            Initial => (24.0, 24.0),
            Final | ActivityFinal => (26.0, 26.0),
            FlowFinal => (24.0, 24.0),
            Choice | Decision | Merge => (32.0, 32.0),
            Junction => (16.0, 16.0),
            Fork | Join => (110.0, 8.0),
            ShallowHistory | DeepHistory => (26.0, 26.0),
            EntryPoint | ExitPoint => (20.0, 20.0),
            Terminate => (22.0, 22.0),
            Action => (120.0, 50.0),
            ObjectNode => (120.0, 46.0),
            SendSignal | AcceptEvent => (130.0, 46.0),
            AcceptTimeEvent => (28.0, 34.0),
            VerticalSwimlane => (440.0, 420.0),
            HorizontalSwimlane => (520.0, 320.0),
            Entity | DbView => (170.0, 90.0),
            Router => (60.0, 44.0),
            Switch => (70.0, 34.0),
            Hub => (64.0, 30.0),
            Server => (44.0, 64.0),
            Firewall | WebFirewall => (60.0, 48.0),
            Ids => (60.0, 44.0),
            Tablet => (44.0, 56.0),
            Printer => (58.0, 46.0),
            IpCamera => (56.0, 40.0),
            LoadBalancer => (64.0, 40.0),
            Pc => (56.0, 50.0),
            Laptop => (60.0, 44.0),
            Phone => (30.0, 52.0),
            AccessPoint => (50.0, 40.0),
            Database => (50.0, 58.0),
            Person => (40.0, 50.0),
            Storage => (50.0, 56.0),
            Cloud => (130.0, 70.0),
            NetworkZone => (320.0, 200.0),
            CentralTopic => (170.0, 64.0),
            Topic => (120.0, 36.0),
            TimeAxis => (720.0, 30.0),
            TimeEvent => (150.0, 34.0),
            TimeMilestone => (70.0, 70.0),
            RelRounded | RelBox => (130.0, 50.0),
            RelCircle => (80.0, 80.0),
            RelGroup => (320.0, 220.0),
            RoadmapBoard => (1090.0, 420.0),
            RoadmapItem => (150.0, 28.0),
            RoadmapGroup => (170.0, 240.0),
            RoadmapLegend => (150.0, 104.0),
        }
    }

    /// Shapes that hold other shapes: drawn first and they carry their contents when moved.
    pub fn is_container(self) -> bool {
        use ShapeKind::*;
        matches!(
            self,
            Package
                | Subsystem
                | Component
                | Instance
                | System
                | Node
                | Device
                | ExecutionEnvironment
                | AltFragment
                | LoopFragment
                | VerticalSwimlane
                | HorizontalSwimlane
                | NetworkZone
                | RelGroup
                | RoadmapBoard
                | RoadmapGroup
        )
    }

    /// Swimlanes, and a roadmap's board (its lanes are partitions).
    pub fn is_swimlane(self) -> bool {
        matches!(self, ShapeKind::VerticalSwimlane | ShapeKind::HorizontalSwimlane | ShapeKind::RoadmapBoard)
    }


    /// Shapes whose name may have line breaks typed with Shift+Enter (Enter alone finishes): mind
    /// map topics and everything on a network diagram (devices, clouds, zones).
    pub fn multiline_name(self) -> bool {
        self.is_topic() || self.is_network_device() || matches!(self, ShapeKind::Cloud | ShapeKind::NetworkZone | ShapeKind::TimeEvent | ShapeKind::TimeMilestone | ShapeKind::RelGroup | ShapeKind::RoadmapItem | ShapeKind::RoadmapGroup) || self.is_rel_node()
    }

    /// Network device pictures (name drawn below them).
    pub fn is_network_device(self) -> bool {
        use ShapeKind::*;
        matches!(self, Router | Switch | Hub | Server | Firewall | WebFirewall | Ids | LoadBalancer | Pc | Laptop | Phone | Tablet | Printer | AccessPoint | IpCamera | Storage | Database | Person)
    }

    /// Small pseudo nodes whose name is shown beside them, not inside.
    pub fn is_pseudo(self) -> bool {
        use ShapeKind::*;
        matches!(
            self,
            Initial
                | Final
                | ActivityFinal
                | FlowFinal
                | Choice
                | Decision
                | Merge
                | Junction
                | Fork
                | Join
                | ShallowHistory
                | DeepHistory
                | EntryPoint
                | ExitPoint
                | Terminate
                | Port
                | ProvidedInterface
                | RequiredInterface
                | AcceptTimeEvent
                | Actor
                | Router
                | Switch
                | Hub
                | Server
                | Firewall
                | WebFirewall
                | Ids
                | LoadBalancer
                | Pc
                | Laptop
                | Phone
                | Tablet
                | Printer
                | AccessPoint
                | IpCamera
                | Storage
                | Database
                | Person
        )
    }

    /// Fixed-size shapes cannot be resized freely.
    pub fn fixed_size(self) -> bool {
        use ShapeKind::*;
        matches!(
            self,
            Initial
                | Final
                | ActivityFinal
                | FlowFinal
                | Junction
                | ShallowHistory
                | DeepHistory
                | EntryPoint
                | ExitPoint
                | Terminate
                | Port
        )
    }

    pub fn has_attributes(self) -> bool {
        use ShapeKind::*;
        matches!(self, Class | Interface | Enumeration | Instance | Entity | DbView | State)
    }

    pub fn has_operations(self) -> bool {
        use ShapeKind::*;
        matches!(self, Class | Interface)
    }

    /// Box shapes that can carry tagged values, drawn in a compartment of their own.
    pub fn has_tagged_values(self) -> bool {
        use ShapeKind::*;
        matches!(
            self,
            Class | Interface | Enumeration | Instance | Entity | DbView | State | Package | Subsystem | Component | Node | Device | ExecutionEnvironment | Artifact | DeploymentSpecification
        )
    }

    pub fn is_lifeline(self) -> bool {
        matches!(self, ShapeKind::Lifeline | ShapeKind::ActorLifeline)
    }

    /// What the attribute list is called for this kind of shape.
    pub fn attributes_label(self) -> &'static str {
        use ShapeKind::*;
        match self {
            Enumeration => "Literals",
            Instance => "Slots",
            Entity | DbView => "Columns",
            State => "Activities",
            _ => "Attributes",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ConnKind {
    Association,
    Aggregation,
    Composition,
    Generalization,
    Realization,
    Dependency,
    Usage,
    Anchor,
    Containment,
    Include,
    Extend,
    Message,
    AsyncMessage,
    ReturnMessage,
    CreateMessage,
    Transition,
    ControlFlow,
    ObjectFlow,
    Link,
    Deployment,
    Manifestation,
    Import,
    Access,
    Merge,
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
    Wireless,
    /// A mind map branch from a topic to one of its sub-topics (drawn as a smooth curve).
    Branch,
    /// Relationship diagram lines: plain, dashed, an arrow, a dashed arrow, arrows both ways.
    RelLine,
    RelDashed,
    RelArrow,
    RelDashedArrow,
    RelTwoWay,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    None,
    OpenArrow,
    Triangle,
    FilledArrow,
    HollowDiamond,
    FilledDiamond,
    CircleCross,
    CrowOne,
    CrowMany,
}

pub struct ConnStyle {
    pub dashed: bool,
    pub start: End,
    pub end: End,
    pub keyword: Option<&'static str>,
}

impl ConnKind {
    pub fn style(self) -> ConnStyle {
        use ConnKind::*;
        let s = |dashed, start, end, keyword| ConnStyle { dashed, start, end, keyword };
        match self {
            Association | Link => s(false, End::None, End::None, None),
            Wireless => s(true, End::None, End::None, None),
            Branch => s(false, End::None, End::None, None),
            RelLine => s(false, End::None, End::None, None),
            RelDashed => s(true, End::None, End::None, None),
            RelArrow => s(false, End::None, End::FilledArrow, None),
            RelDashedArrow => s(true, End::None, End::FilledArrow, None),
            RelTwoWay => s(false, End::FilledArrow, End::FilledArrow, None),
            Aggregation => s(false, End::HollowDiamond, End::None, None),
            Composition => s(false, End::FilledDiamond, End::None, None),
            Generalization => s(false, End::None, End::Triangle, None),
            Realization => s(true, End::None, End::Triangle, None),
            Dependency => s(true, End::None, End::OpenArrow, None),
            Usage => s(true, End::None, End::OpenArrow, Some("use")),
            Anchor => s(true, End::None, End::None, None),
            Containment => s(false, End::None, End::CircleCross, None),
            Include => s(true, End::None, End::OpenArrow, Some("include")),
            Extend => s(true, End::None, End::OpenArrow, Some("extend")),
            Message => s(false, End::None, End::FilledArrow, None),
            AsyncMessage => s(false, End::None, End::OpenArrow, None),
            ReturnMessage => s(true, End::None, End::OpenArrow, None),
            CreateMessage => s(true, End::None, End::OpenArrow, Some("create")),
            Transition | ControlFlow | ObjectFlow => s(false, End::None, End::OpenArrow, None),
            Deployment => s(true, End::None, End::OpenArrow, Some("deploy")),
            Manifestation => s(true, End::None, End::OpenArrow, Some("manifest")),
            Import => s(true, End::None, End::OpenArrow, Some("import")),
            Access => s(true, End::None, End::OpenArrow, Some("access")),
            Merge => s(true, End::None, End::OpenArrow, Some("merge")),
            OneToOne => s(false, End::CrowOne, End::CrowOne, None),
            OneToMany => s(false, End::CrowOne, End::CrowMany, None),
            ManyToOne => s(false, End::CrowMany, End::CrowOne, None),
            ManyToMany => s(false, End::CrowMany, End::CrowMany, None),
        }
    }

    pub fn is_message(self) -> bool {
        use ConnKind::*;
        matches!(self, Message | AsyncMessage | ReturnMessage | CreateMessage)
    }

    /// Relationship diagram lines.
    pub fn is_rel(self) -> bool {
        use ConnKind::*;
        matches!(self, RelLine | RelDashed | RelArrow | RelDashedArrow | RelTwoWay)
    }

    pub fn is_erd(self) -> bool {
        use ConnKind::*;
        matches!(self, OneToOne | OneToMany | ManyToOne | ManyToMany)
    }

    /// May a connector of this kind start and end on the same shape?
    /// Association-like lines whose ends have navigability.
    pub fn has_navigability(self) -> bool {
        matches!(self, ConnKind::Association | ConnKind::Aggregation | ConnKind::Composition)
    }

    pub fn allows_self(self) -> bool {
        use ConnKind::*;
        matches!(self, Association | Message | AsyncMessage | Transition | ControlFlow | Dependency | OneToMany | ManyToOne)
    }
}

impl ShapeKind {
    /// Mind map topics (the central topic and the ones branching off it).
    pub fn is_topic(self) -> bool {
        matches!(self, ShapeKind::CentralTopic | ShapeKind::Topic)
    }

    /// A relationship diagram's nodes (not its groups).
    pub fn is_rel_node(self) -> bool {
        matches!(self, ShapeKind::RelRounded | ShapeKind::RelBox | ShapeKind::RelCircle)
    }
}

/// The given mind map topics and every topic below them (following Branch lines from parent to
/// child), the given ones first. Used to move and delete a topic with its sub-topics.
pub fn mind_subtree(d: &Diagram, roots: &[u64]) -> Vec<u64> {
    let mut ids: Vec<u64> = roots.to_vec();
    let mut i = 0;
    while i < ids.len() {
        let id = ids[i];
        for c in &d.connectors {
            if c.kind == ConnKind::Branch && c.from == id && !ids.contains(&c.to) && d.shape(c.to).map(|s| s.kind.is_topic()).unwrap_or(false) {
                ids.push(c.to);
            }
        }
        i += 1;
    }
    ids
}

/// The topic a mind map topic branches off (its parent), if any.
pub fn mind_parent(d: &Diagram, id: u64) -> Option<u64> {
    d.connectors.iter().find(|c| c.kind == ConnKind::Branch && c.to == id && c.from != id).map(|c| c.from)
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Shape {
    pub id: u64,
    pub kind: ShapeKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub name: String,
    /// The user's stereotypes, shown together as «a, b». Saved under "stereotype": as a plain
    /// string when there is one (as files from before several were allowed), as a list otherwise.
    #[serde(default, rename = "stereotype", with = "stereotype_list")]
    pub stereotypes: Vec<String>,
    /// The user's tagged values (name = value), shown in a compartment of their own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tagged_values: Vec<TaggedValue>,
    #[serde(default)]
    pub attributes: Vec<String>,
    #[serde(default)]
    pub operations: Vec<String>,
    #[serde(default)]
    pub fill: Option<[u8; 4]>,
    #[serde(default)]
    pub documentation: String,
    /// Font family for this shape's text (None = the application's diagram font).
    #[serde(default)]
    pub font: Option<String>,
    /// Text size for this shape (None = the application's text size).
    #[serde(default)]
    pub font_size: Option<f32>,
    /// Draw this shape's text in bold (files from before it read as not bold).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
    /// Which way a required interface (socket) opens: 0 right, 1 down, 2 left, 3 up.
    #[serde(default)]
    pub orient: u8,
    /// Hide the small component icon in a Component's corner.
    #[serde(default)]
    pub hide_icon: bool,
    /// Hide this class's (or interface's) attribute compartment.
    #[serde(default)]
    pub hide_attributes: bool,
    /// Hide this class's (or interface's) operation compartment.
    #[serde(default)]
    pub hide_operations: bool,
    /// Sequence lifelines: heights (diagram units) where the user split its activation; an
    /// activation still open there ends, and the next message starts a new one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub splits: Vec<f32>,
    /// Sequence lifelines: activation stretches the user dragged out, as [top, bottom, depth];
    /// they join the activations they overlap.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub act_spans: Vec<[f32; 3]>,
    /// Alternative combined fragments: the lines between its sections, top to bottom (height
    /// from the fragment's top, in diagram units) with each lower section's guard. None = one
    /// [else] section from halfway down (files from before sections could be changed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dividers: Option<Vec<Divider>>,
    /// Swimlanes: the partitions side by side (left to right, or top to bottom), each with its
    /// width (height) in diagram units; the last one fills what's left. None = a swimlane from
    /// before partitions, shown as one partition named after the shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partitions: Option<Vec<Partition>>,
    /// Where the name shown beside the shape was dragged to (offset from its usual place).
    #[serde(default)]
    pub label_offset: (f32, f32),
    /// A folded mind map topic: its sub-topics (every level) and their lines, kept out of the
    /// diagram until it is unfolded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fold: Option<Box<Fold>>,
    /// A mind map topic: how the branches to its sub-topics are drawn (a `render::STYLE_*`
    /// code from `mindlayout::BRANCH_STYLES`). None = the same as its parent topic's (a root's:
    /// its structure's own).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_style: Option<u8>,
    /// A mind map topic's outline: `TOPIC_CAPSULE`, `TOPIC_ROUNDED` or `TOPIC_UNDERLINE`.
    /// None = its kind's own (a central topic's capsule, a topic's rounded box).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic_shape: Option<u8>,
    /// A mind map topic's outline colour (None = the diagram's line colour).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_color: Option<[u8; 4]>,
    /// A mind map topic's outline: `BORDER_SOLID` (None), `BORDER_DASHED` or `BORDER_NONE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_style: Option<u8>,
    /// A mind map topic's markers (ids from `MARKERS`), shown in front of its name in the
    /// table's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<String>,
    /// A timeline axis's period and look, or a timeline event's marker (None = the defaults,
    /// `Shape::timeline`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeline: Option<Timeline>,
    /// A relationship node's picture: PNG as base64 text (`picture`), shown filling the node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// A roadmap legend's chip colours, one per label in `attributes` (empty: a legend from
    /// before they could be changed, the five `ROAD_STATUSES`); see `legend_entries`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub legend_colors: Vec<[u8; 4]>,
}

/// A timeline axis: the period it spans (`start` at its left or top end, `end` at the other),
/// a tick every `step` (none when 0), its look (`AXIS_*`) and direction. A timeline event uses
/// only `style`, its marker (`MARK_*`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Timeline {
    pub start: f64,
    pub end: f64,
    pub step: f64,
    #[serde(default)]
    pub style: u8,
    #[serde(default)]
    pub vertical: bool,
}

pub const AXIS_LINE: u8 = 0;
pub const AXIS_BAND: u8 = 1;
pub const AXIS_CHEVRONS: u8 = 2;
pub const AXIS_STYLES: [(u8, &str); 3] = [(AXIS_LINE, "Line"), (AXIS_BAND, "Band"), (AXIS_CHEVRONS, "Chevrons")];
pub const MARK_FLAG: u8 = 0;
pub const MARK_DOT: u8 = 1;
pub const MARK_PIN: u8 = 2;
/// A filled diamond on the axis (where a pin's dot would be).
pub const MARK_MILESTONE: u8 = 3;
/// No marker: only the line (meeting the label at its middle, like a dot's).
pub const MARK_NONE: u8 = 4;
pub const MARK_STYLES: [(u8, &str); 5] = [(MARK_NONE, "None"), (MARK_FLAG, "Flag"), (MARK_DOT, "Dot"), (MARK_PIN, "Pin"), (MARK_MILESTONE, "Milestone")];

/// A number as a tick label: whole numbers without decimals.
pub fn time_label(v: f64, step: f64) -> String {
    if step.fract() == 0.0 && (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Where a timeline event's line meets the axis it stands over (the nearest axis whose span
/// covers it) and where it meets the event, in diagram units, and whether the event is before
/// the axis (above it, or left of a vertical one). None when no axis is under or beside it, or
/// the event sits on the axis.
///
/// Across a horizontal axis the line drops from the event's centre (a flag: its left edge,
/// up to its top) to the axis; beside a vertical axis it runs from the event's near side at its
/// middle (a flag: along its bottom to its left edge, where the flag's pole stands). It ends on
/// a line axis's line, or on the near edge of a band or chevrons.
pub fn timeline_stem(d: &Diagram, ev: &Shape) -> Option<((f32, f32), (f32, f32), bool)> {
    stem_to(d, ev).map(|(_, s)| s)
}

/// `timeline_stem` with the id of the axis the line goes to.
fn stem_to(d: &Diagram, ev: &Shape) -> Option<(u64, ((f32, f32), (f32, f32), bool))> {
    let mark = ev.timeline().style;
    let mut best: Option<(f32, (u64, ((f32, f32), (f32, f32), bool)))> = None;
    for a in d.shapes.iter().filter(|s| s.kind == ShapeKind::TimeAxis) {
        let t = a.timeline();
        let line = t.style == AXIS_LINE;
        let cand = if !t.vertical {
            let x = if mark == MARK_FLAG { ev.x } else { ev.x + ev.w / 2.0 };
            if x < a.x - 0.5 || x > a.x + a.w + 0.5 {
                continue;
            }
            let cy = a.y + a.h / 2.0;
            let before = ev.y + ev.h / 2.0 < cy;
            let ay = if line { cy } else if before { a.y } else { a.y + a.h };
            let ly = if mark == MARK_FLAG {
                if before { ev.y } else { ev.y + ev.h }
            } else if before {
                ev.y + ev.h
            } else {
                ev.y
            };
            let near = if before { ev.y + ev.h } else { ev.y };
            if (before && near > ay) || (!before && near < ay) {
                continue;
            }
            ((x, ay), (x, ly), before)
        } else {
            let y = if mark == MARK_FLAG { ev.y + ev.h } else { ev.y + ev.h / 2.0 };
            if y < a.y - 0.5 || y > a.y + a.h + 0.5 {
                continue;
            }
            let cx = a.x + a.w / 2.0;
            let before = ev.x + ev.w / 2.0 < cx;
            let ax = if line { cx } else if before { a.x } else { a.x + a.w };
            let near = if before { ev.x + ev.w } else { ev.x };
            if (before && near > ax) || (!before && near < ax) {
                continue;
            }
            let lx = if mark == MARK_FLAG { ev.x } else { near };
            ((ax, y), (lx, y), before)
        };
        let dist = ((cand.0 .0 - cand.1 .0).powi(2) + (cand.0 .1 - cand.1 .1).powi(2)).sqrt();
        if best.as_ref().map(|b| dist < b.0).unwrap_or(true) {
            best = Some((dist, (a.id, cand)));
        }
    }
    best.map(|b| b.1)
}

/// Put `axis` (a timeline axis just turned between across and down: its box already turned)
/// in place of the one with its id, and move every event whose line went to the old one so it
/// meets the turned axis at the same place along it, on the matching side (above ↔ left,
/// below ↔ right) and as far from it as before (at least 16). Each moved event is narrowed to
/// `fit` (the width its name needs), so its line ends next to its name.
pub fn turn_time_axis(d: &mut Diagram, axis: Shape, fit: impl Fn(&Shape) -> f32) {
    let Some(old) = d.shape(axis.id).cloned() else { return };
    let (ot, nt) = (old.timeline(), axis.timeline());
    let moves: Vec<(u64, f32, f32, f32)> = d
        .shapes
        .iter()
        .filter(|e| e.kind == ShapeKind::TimeEvent)
        .filter_map(|e| {
            let (aid, ((ax, ay), _, before)) = stem_to(d, e)?;
            if aid != old.id {
                return None;
            }
            let flag = e.timeline().style == MARK_FLAG;
            let w = fit(e).min(e.w).max(1.0);
            // its place along the old axis (0..1) and its gap from it
            let (k, gap) = if ot.vertical {
                ((ay - old.y) / old.h.max(1.0), if before { ax - (e.x + e.w) } else { e.x - ax })
            } else {
                ((ax - old.x) / old.w.max(1.0), if before { ay - (e.y + e.h) } else { e.y - ay })
            };
            let gap = gap.max(16.0);
            let line = nt.style == AXIS_LINE;
            let at = if nt.vertical {
                let along = axis.y + k * axis.h;
                let edge = if line { axis.x + axis.w / 2.0 } else if before { axis.x } else { axis.x + axis.w };
                (if before { edge - gap - w } else { edge + gap }, if flag { along - e.h } else { along - e.h / 2.0 })
            } else {
                let along = axis.x + k * axis.w;
                let edge = if line { axis.y + axis.h / 2.0 } else if before { axis.y } else { axis.y + axis.h };
                (if flag { along } else { along - w / 2.0 }, if before { edge - gap - e.h } else { edge + gap })
            };
            Some((e.id, at.0, at.1, w))
        })
        .collect();
    for (id, x, y, w) in moves {
        if let Some(e) = d.shape_mut(id) {
            e.x = x;
            e.y = y;
            e.w = w;
        }
    }
    if let Some(a) = d.shape_mut(axis.id) {
        *a = axis;
    }
}

/// Put `axis` (a timeline axis made longer or shorter, by its handles or W/H) in place of the
/// one with its id, and move every event whose line went to the old one along it so it keeps
/// its share of the length (its distance from the axis stays). A move without a change of
/// length, or a turn, leaves the events where they are.
pub fn stretch_time_axis(d: &mut Diagram, axis: Shape) {
    if let Some(old) = d.shape(axis.id).cloned() {
        let (ot, nt) = (old.timeline(), axis.timeline());
        let vert = nt.vertical;
        let (o0, ol, n0, nl) = if vert { (old.y, old.h, axis.y, axis.h) } else { (old.x, old.w, axis.x, axis.w) };
        if ot.vertical == vert && ol > 0.0 && (ol - nl).abs() > 1e-3 {
            let moves: Vec<(u64, f32)> = d
                .shapes
                .iter()
                .filter(|e| e.kind == ShapeKind::TimeEvent)
                .filter_map(|e| {
                    let (aid, ((ax, ay), _, _)) = stem_to(d, e)?;
                    let along = if vert { ay } else { ax };
                    (aid == old.id).then(|| (e.id, n0 + (along - o0) / ol * nl - along))
                })
                .collect();
            for (id, delta) in moves {
                if let Some(e) = d.shape_mut(id) {
                    if vert {
                        e.y += delta;
                    } else {
                        e.x += delta;
                    }
                }
            }
        }
    }
    if let Some(a) = d.shape_mut(axis.id) {
        *a = axis;
    }
}

/// How a marker is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MarkerLook {
    /// A coloured dot.
    Tag([u8; 3]),
    /// A number on a coloured dot.
    Priority(u8, [u8; 3]),
    /// A ring filled clockwise from the top in eighths (8 = done: a full dot with a tick).
    Progress(u8),
    /// An emoji drawn in one colour.
    Symbol(&'static str, [u8; 3]),
}

/// One marker a mind map topic can carry.
pub struct MarkerDef {
    pub id: &'static str,
    /// Index into `MARKER_GROUPS`.
    pub group: u8,
    pub label: &'static str,
    pub look: MarkerLook,
}

/// Marker groups. A topic carries at most one marker of each group but the last (symbols).
pub const MARKER_GROUPS: [&str; 4] = ["Tag", "Priority", "Task progress", "Symbols"];

const fn mk(id: &'static str, group: u8, label: &'static str, look: MarkerLook) -> MarkerDef {
    MarkerDef { id, group, label, look }
}

pub const MARKERS: &[MarkerDef] = &[
    mk("tag-red", 0, "Red", MarkerLook::Tag([0xE5, 0x39, 0x35])),
    mk("tag-orange", 0, "Orange", MarkerLook::Tag([0xFB, 0x8C, 0x00])),
    mk("tag-yellow", 0, "Yellow", MarkerLook::Tag([0xFD, 0xD8, 0x35])),
    mk("tag-green", 0, "Green", MarkerLook::Tag([0x43, 0xA0, 0x47])),
    mk("tag-blue", 0, "Blue", MarkerLook::Tag([0x1E, 0x88, 0xE5])),
    mk("tag-purple", 0, "Purple", MarkerLook::Tag([0x8E, 0x24, 0xAA])),
    mk("tag-brown", 0, "Brown", MarkerLook::Tag([0x79, 0x55, 0x48])),
    mk("tag-black", 0, "Black", MarkerLook::Tag([0x21, 0x21, 0x21])),
    mk("tag-white", 0, "White", MarkerLook::Tag([0xFF, 0xFF, 0xFF])),
    mk("priority-1", 1, "Priority 1", MarkerLook::Priority(1, [0xE5, 0x39, 0x35])),
    mk("priority-2", 1, "Priority 2", MarkerLook::Priority(2, [0xFB, 0x8C, 0x00])),
    mk("priority-3", 1, "Priority 3", MarkerLook::Priority(3, [0xFD, 0xD8, 0x35])),
    mk("priority-4", 1, "Priority 4", MarkerLook::Priority(4, [0x43, 0xA0, 0x47])),
    mk("priority-5", 1, "Priority 5", MarkerLook::Priority(5, [0x1E, 0x88, 0xE5])),
    mk("task-0", 2, "Not started", MarkerLook::Progress(0)),
    mk("task-1", 2, "1/8 done", MarkerLook::Progress(1)),
    mk("task-2", 2, "2/8 done", MarkerLook::Progress(2)),
    mk("task-3", 2, "3/8 done", MarkerLook::Progress(3)),
    mk("task-4", 2, "4/8 done", MarkerLook::Progress(4)),
    mk("task-5", 2, "5/8 done", MarkerLook::Progress(5)),
    mk("task-6", 2, "6/8 done", MarkerLook::Progress(6)),
    mk("task-7", 2, "7/8 done", MarkerLook::Progress(7)),
    mk("task-done", 2, "Done", MarkerLook::Progress(8)),
    mk("like", 3, "Like", MarkerLook::Symbol("\u{1F44D}", [0xF9, 0xA8, 0x25])),
    mk("dislike", 3, "Dislike", MarkerLook::Symbol("\u{1F44E}", [0x6D, 0x4C, 0x41])),
    mk("idea", 3, "Idea", MarkerLook::Symbol("\u{1F4A1}", [0xF5, 0xB4, 0x00])),
    mk("lightning", 3, "Lightning", MarkerLook::Symbol("\u{26A1}", [0xFF, 0xA0, 0x00])),
    mk("phone", 3, "Phone", MarkerLook::Symbol("\u{1F4DE}", [0xE5, 0x39, 0x35])),
    mk("pencil", 3, "Pencil", MarkerLook::Symbol("\u{270F}", [0xFB, 0x8C, 0x00])),
    mk("exclamation", 3, "Exclamation mark", MarkerLook::Symbol("\u{2757}", [0xE5, 0x39, 0x35])),
    mk("question", 3, "Question mark", MarkerLook::Symbol("\u{2753}", [0x1E, 0x88, 0xE5])),
    mk("airplane", 3, "Airplane", MarkerLook::Symbol("\u{2708}", [0x1E, 0x88, 0xE5])),
    mk("train", 3, "Train", MarkerLook::Symbol("\u{1F686}", [0x00, 0x89, 0x7B])),
    mk("car", 3, "Car", MarkerLook::Symbol("\u{1F697}", [0xE5, 0x39, 0x35])),
    mk("bicycle", 3, "Bicycle", MarkerLook::Symbol("\u{1F6B2}", [0x3F, 0x51, 0xB5])),
    mk("exit", 3, "Emergency exit", MarkerLook::Symbol("\u{1F3C3}", [0x2E, 0x7D, 0x32])),
    mk("fire", 3, "Fire", MarkerLook::Symbol("\u{1F525}", [0xF4, 0x51, 0x1E])),
    mk("extinguisher", 3, "Fire extinguisher", MarkerLook::Symbol("\u{1F9EF}", [0xD3, 0x2F, 0x2F])),
    mk("music", 3, "Music note", MarkerLook::Symbol("\u{1F3B5}", [0x5E, 0x35, 0xB1])),
    mk("heart", 3, "Heart", MarkerLook::Symbol("\u{2764}", [0xE5, 0x39, 0x35])),
    mk("hundred", 3, "100 points", MarkerLook::Symbol("\u{1F4AF}", [0xD3, 0x2F, 0x2F])),
    mk("looking", 3, "Looking into it", MarkerLook::Symbol("\u{1F440}", [0x45, 0x5A, 0x64])),
];

/// The marker with this id (None for an id this version doesn't know).
pub fn marker_def(id: &str) -> Option<&'static MarkerDef> {
    MARKERS.iter().find(|m| m.id == id)
}

/// Put marker `id` on (`on`) or off a topic's list. Putting one on replaces another of its
/// group (but symbols stack); the list stays in the table's order.
pub fn set_marker(list: &mut Vec<String>, id: &str, on: bool) {
    let Some(def) = marker_def(id) else { return };
    list.retain(|m| m != id && !(def.group + 1 < MARKER_GROUPS.len() as u8 && marker_def(m).map(|d| d.group) == Some(def.group)));
    if on {
        list.push(id.to_string());
    }
    let pos = |m: &String| MARKERS.iter().position(|d| d.id == m).unwrap_or(usize::MAX);
    list.sort_by_key(pos);
}

/// Mind map topic outlines (`Shape::topic_shape`): the central topic's capsule, a topic's
/// rounded box, or only a line under the name.
pub const TOPIC_CAPSULE: u8 = 0;
pub const TOPIC_ROUNDED: u8 = 1;
pub const TOPIC_UNDERLINE: u8 = 2;
pub const TOPIC_SHAPES: [(u8, &str); 3] = [(TOPIC_CAPSULE, "Capsule"), (TOPIC_ROUNDED, "Rounded rectangle"), (TOPIC_UNDERLINE, "Underline")];
/// Mind map topic outline lines (`Shape::border_style`).
pub const BORDER_SOLID: u8 = 0;
pub const BORDER_DASHED: u8 = 1;
pub const BORDER_NONE: u8 = 2;
pub const BORDER_STYLES: [(u8, &str); 3] = [(BORDER_SOLID, "Solid"), (BORDER_DASHED, "Dashed"), (BORDER_NONE, "None")];

/// A relationship node's outlines, as Properties offers them.
pub const REL_NODES: [(ShapeKind, &str); 3] = [(ShapeKind::RelRounded, "Rounded Box"), (ShapeKind::RelBox, "Box"), (ShapeKind::RelCircle, "Circle")];

/// What a folded mind map topic keeps: the shapes below it and every line touching them.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Fold {
    pub shapes: Vec<Shape>,
    pub connectors: Vec<Connector>,
}

impl Fold {
    /// How many topics are folded away, nested folds included.
    pub fn topics(&self) -> usize {
        self.shapes.iter().filter(|s| s.kind.is_topic()).map(|s| 1 + s.fold.as_ref().map(|f| f.topics()).unwrap_or(0)).sum()
    }

    /// The largest id inside, nested folds included.
    pub fn max_id(&self) -> u64 {
        let s = self.shapes.iter().map(|s| s.id.max(s.fold.as_ref().map(|f| f.max_id()).unwrap_or(0))).max().unwrap_or(0);
        s.max(self.connectors.iter().map(|c| c.id).max().unwrap_or(0))
    }
}

/// Whether a mind map topic can fold: a Topic (never the central topic) that branches off
/// another topic and has sub-topics, or is folded already.
pub fn mind_foldable(d: &Diagram, id: u64) -> bool {
    let Some(s) = d.shape(id) else { return false };
    s.kind == ShapeKind::Topic && (s.fold.is_some() || (mind_parent(d, id).is_some() && d.connectors.iter().any(|c| c.kind == ConnKind::Branch && c.from == id && c.to != id && d.shape(c.to).map(|k| k.kind.is_topic()).unwrap_or(false))))
}

/// Fold topic `id`: its sub-topics (every level) leave the diagram with every line touching
/// them and are kept in it. False when there is nothing to fold.
pub fn mind_fold(d: &mut Diagram, id: u64) -> bool {
    if !mind_foldable(d, id) || d.shape(id).map(|s| s.fold.is_some()).unwrap_or(true) {
        return false;
    }
    let below: std::collections::HashSet<u64> = mind_subtree(d, &[id]).into_iter().filter(|x| *x != id).collect();
    if below.is_empty() {
        return false;
    }
    let mut fold = Fold::default();
    let (keep, gone): (Vec<Shape>, Vec<Shape>) = std::mem::take(&mut d.shapes).into_iter().partition(|s| !below.contains(&s.id));
    d.shapes = keep;
    fold.shapes = gone;
    let (keep, gone): (Vec<Connector>, Vec<Connector>) = std::mem::take(&mut d.connectors).into_iter().partition(|c| !below.contains(&c.from) && !below.contains(&c.to));
    d.connectors = keep;
    fold.connectors = gone;
    if let Some(s) = d.shape_mut(id) {
        s.fold = Some(Box::new(fold));
    }
    true
}

/// Unfold topic `id`: what it kept comes back into the diagram. A kept shape or line whose id
/// is taken meanwhile (a pasted copy) gets a new one from `fresh`. False when it isn't folded.
pub fn mind_unfold(d: &mut Diagram, id: u64, mut fresh: impl FnMut() -> u64) -> bool {
    let Some(fold) = d.shape_mut(id).and_then(|s| s.fold.take()) else { return false };
    let Fold { mut shapes, mut connectors } = *fold;
    let mut taken: std::collections::HashSet<u64> = d.shapes.iter().map(|s| s.id).chain(d.connectors.iter().map(|c| c.id)).collect();
    let mut map = std::collections::HashMap::new();
    for s in shapes.iter_mut() {
        if !taken.insert(s.id) {
            let n = fresh();
            map.insert(s.id, n);
            s.id = n;
            taken.insert(n);
        }
    }
    for c in connectors.iter_mut() {
        if !taken.insert(c.id) {
            c.id = fresh();
            taken.insert(c.id);
        }
        if let Some(n) = map.get(&c.from) {
            c.from = *n;
        }
        if let Some(n) = map.get(&c.to) {
            c.to = *n;
        }
    }
    d.shapes.extend(shapes);
    d.connectors.extend(connectors);
    true
}

/// A line between two sections of an alternative combined fragment.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Divider {
    /// Height below the fragment's top, in diagram units.
    pub y: f32,
    /// The guard of the section below the line ("else", a condition, or empty).
    #[serde(default)]
    pub guard: String,
}

/// One partition of a swimlane.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Partition {
    #[serde(default)]
    pub name: String,
    /// Width (vertical swimlane) or height (horizontal), in diagram units.
    pub size: f32,
}

/// A roadmap board's right-hand column, where each lane's name sits in a box.
pub const ROAD_LABEL_W: f32 = 130.0;
/// A roadmap item's statuses, in the legend's order, with the fill each gives (None: plain
/// white, "In progress").
pub const ROAD_STATUSES: [(&str, Option<[u8; 3]>); 5] = [
    ("In progress", None),
    ("Planned", Some([255, 240, 40])),
    ("Unclear", Some([252, 228, 214])),
    ("At risk", Some([229, 57, 53])),
    ("Done", Some([214, 232, 248])),
];
/// The fewest and most chips a roadmap legend has.
pub const ROAD_LEGEND_MIN: usize = 1;
pub const ROAD_LEGEND_MAX: usize = 10;
/// The colour a new legend chip starts with.
pub const ROAD_LEGEND_NEW: [u8; 3] = [220, 220, 220];
/// A `ROAD_STATUSES` fill as a colour (plain white for "In progress").
pub fn road_status_rgb(c: Option<[u8; 3]>) -> [u8; 3] {
    c.unwrap_or([255, 255, 255])
}
/// The colours a new roadmap legend starts with: the statuses'.
pub fn road_default_legend_colors() -> Vec<[u8; 4]> {
    ROAD_STATUSES
        .iter()
        .map(|(_, c)| {
            let c = road_status_rgb(*c);
            [c[0], c[1], c[2], 255]
        })
        .collect()
}
/// A roadmap legend's chips, in order: (label, colour). A legend from before its colours could
/// be changed has the five statuses; there is always at least one chip and at most ten.
pub fn legend_entries(s: &Shape) -> Vec<(String, [u8; 3])> {
    let label = |i: usize| s.attributes.get(i).cloned().unwrap_or_default();
    let mut v: Vec<(String, [u8; 3])> = if s.legend_colors.is_empty() {
        ROAD_STATUSES.iter().enumerate().map(|(i, (_, c))| (label(i), road_status_rgb(*c))).collect()
    } else {
        s.legend_colors.iter().enumerate().map(|(i, c)| (label(i), [c[0], c[1], c[2]])).collect()
    };
    v.truncate(ROAD_LEGEND_MAX);
    if v.len() < ROAD_LEGEND_MIN {
        v.push((label(0), road_status_rgb(ROAD_STATUSES[0].1)));
    }
    v
}
/// Store `entries` as legend `s`'s labels and colours.
pub fn set_legend_entries(s: &mut Shape, entries: &[(String, [u8; 3])]) {
    s.attributes = entries.iter().map(|(l, _)| l.clone()).collect();
    s.legend_colors = entries.iter().map(|(_, c)| [c[0], c[1], c[2], 255]).collect();
}
/// The diagram's roadmap legend (its first), whose chips are the items' statuses.
pub fn road_legend(d: &Diagram) -> Option<&Shape> {
    d.shapes.iter().find(|s| s.kind == ShapeKind::RoadmapLegend)
}
/// A roadmap item's fill as a colour (no fill: plain white).
pub fn road_fill_rgb(fill: Option<[u8; 4]>) -> [u8; 3] {
    fill.map(|f| [f[0], f[1], f[2]]).unwrap_or([255, 255, 255])
}
/// Which of the status colours `colors` a roadmap item's fill stands for, if any.
pub fn road_status(fill: Option<[u8; 4]>, colors: &[[u8; 3]]) -> Option<usize> {
    let f = road_fill_rgb(fill);
    colors.iter().position(|c| *c == f)
}

/// Thickness of a swimlane's header strips (its name, and each partition's name).
pub const LANE_HEAD: f32 = 28.0;
/// The narrowest a partition gets.
pub const PART_MIN: f32 = 30.0;

/// Room at the top of an alt fragment for its tab and first guard.
pub const ALT_HEAD: f32 = 34.0;

impl Shape {
    /// A mind map topic's outline as drawn (its own choice, else its kind's).
    /// A timeline axis's period and look, or an event's marker (with the defaults filled in:
    /// 2020 to 2030 by 1, a line; a dot).
    pub fn timeline(&self) -> Timeline {
        self.timeline.unwrap_or(Timeline { start: 2020.0, end: 2030.0, step: 1.0, style: if self.kind == ShapeKind::TimeEvent { MARK_DOT } else { AXIS_LINE }, vertical: false })
    }

    /// A timeline axis's tick labels, first (left or top) to last, one per tick; an empty one is
    /// a tick without a label. They are the axis's lines (`attributes`); an axis without any
    /// (a new one, or one saved before ticks were typed) counts `start` to `end` by `step`.
    pub fn axis_ticks(&self) -> Vec<String> {
        if !self.attributes.is_empty() {
            return self.attributes.clone();
        }
        let t = self.timeline();
        if t.step <= 0.0 || t.end <= t.start || !t.step.is_finite() {
            return vec![];
        }
        let n = ((t.end - t.start) / t.step + 1e-6).floor().min(500.0) as usize;
        (0..=n).map(|i| time_label(t.start + i as f64 * t.step, t.step)).collect()
    }

    /// A relationship node showing a picture: its name goes below it.
    pub fn picture_below(&self) -> bool {
        self.kind.is_rel_node() && self.image.is_some()
    }

    pub fn topic_look(&self) -> u8 {
        self.topic_shape.unwrap_or(if self.kind == ShapeKind::CentralTopic { TOPIC_CAPSULE } else { TOPIC_ROUNDED })
    }
    /// A topic drawn as a line under its name: its branches meet that line, not its middle.
    pub fn underlined(&self) -> bool {
        self.kind.is_topic() && self.topic_look() == TOPIC_UNDERLINE
    }
    /// A shape with no name, text or styling: everything but its kind and place left empty.
    pub fn new(id: u64, kind: ShapeKind, x: f32, y: f32, w: f32, h: f32) -> Self {
        Shape {
            id,
            kind,
            x,
            y,
            w,
            h,
            name: String::new(),
            stereotypes: Vec::new(),
            tagged_values: Vec::new(),
            attributes: Vec::new(),
            operations: Vec::new(),
            fill: None,
            documentation: String::new(),
            font: None,
            font_size: None,
            bold: false,
            orient: 0,
            hide_icon: false,
            hide_attributes: false,
            hide_operations: false,
            fold: None,
            branch_style: None,
            topic_shape: None,
            border_color: None,
            border_style: None,
            markers: Vec::new(),
            timeline: None,
            image: None,
            legend_colors: Vec::new(),
            splits: Vec::new(),
            act_spans: Vec::new(),
            dividers: None,
            partitions: None,
            label_offset: (0.0, 0.0),
        }
    }

    /// The section lines of an alternative fragment, top to bottom.
    pub fn alt_dividers(&self) -> Vec<Divider> {
        match &self.dividers {
            Some(v) => v.clone(),
            None if self.kind == ShapeKind::AltFragment => vec![Divider { y: self.h / 2.0, guard: "else".into() }],
            None => vec![],
        }
    }
    fn lane_vertical(&self) -> bool {
        !matches!(self.kind, ShapeKind::HorizontalSwimlane | ShapeKind::RoadmapBoard)
    }
    /// A roadmap board's column labels (one per column; an empty one is a column without a
    /// label). A board without any shows twelve months.
    pub fn roadmap_columns(&self) -> Vec<String> {
        if self.attributes.is_empty() {
            (1..=12).map(|m| m.to_string()).collect()
        } else {
            self.attributes.clone()
        }
    }
    /// The width of a roadmap board's time columns together (left of its lane-name column).
    pub fn roadmap_time_width(&self) -> f32 {
        (self.w - ROAD_LABEL_W).max(20.0)
    }
    /// A swimlane's length across its partitions (width, or height when horizontal).
    pub fn lane_length(&self) -> f32 {
        if self.lane_vertical() { self.w } else { self.h }
    }
    /// A swimlane's partitions (one named after the shape for swimlanes from before partitions).
    pub fn lane_partitions(&self) -> Vec<Partition> {
        match &self.partitions {
            Some(v) if !v.is_empty() => v.clone(),
            _ => vec![Partition { name: self.name.clone(), size: self.lane_length() }],
        }
    }
    /// Whether the swimlane shows its own name in a header across its partitions.
    pub fn lane_titled(&self) -> bool {
        self.kind != ShapeKind::RoadmapBoard && self.partitions.is_some() && !self.name.trim().is_empty()
    }
    /// Each partition's start and length along the swimlane; the last fills the rest.
    pub fn partition_spans(&self) -> Vec<(f32, f32)> {
        let parts = self.lane_partitions();
        let total = self.lane_length().max(0.0);
        let n = parts.len();
        let mut out = Vec::new();
        let mut at = 0.0;
        for (i, p) in parts.iter().enumerate() {
            let rest = (total - at).max(0.0);
            let len = if i + 1 == n {
                rest
            } else {
                let lo = PART_MIN.min(rest);
                let hi = (rest - (n - i - 1) as f32 * PART_MIN).max(lo);
                p.size.clamp(lo, hi)
            };
            out.push((at, len));
            at += len;
        }
        out
    }
    /// The header strip of partition `i` (x, y, w, h in diagram units).
    pub fn partition_header(&self, i: usize) -> Option<(f32, f32, f32, f32)> {
        let (at, len) = *self.partition_spans().get(i)?;
        if self.kind == ShapeKind::RoadmapBoard {
            // the lane's name box, in the middle of the right-hand column
            let col = ROAD_LABEL_W.min(self.w);
            let bw = (col - 20.0).max(10.0);
            let bh = 28.0f32.min((len - 8.0).max(10.0));
            return Some((self.x + self.w - col + (col - bw) / 2.0, self.y + at + len / 2.0 - bh / 2.0, bw, bh));
        }
        let head0 = if self.lane_titled() { LANE_HEAD } else { 0.0 };
        Some(if self.lane_vertical() {
            (self.x + at, self.y + head0, len, LANE_HEAD.min((self.h - head0).max(0.0)))
        } else {
            (self.x + head0, self.y + at, LANE_HEAD.min((self.w - head0).max(0.0)), len)
        })
    }
    /// The header strip with the swimlane's own name, when it has one.
    pub fn lane_title_rect(&self) -> Option<(f32, f32, f32, f32)> {
        if !self.lane_titled() {
            return None;
        }
        Some(if self.lane_vertical() { (self.x, self.y, self.w, LANE_HEAD.min(self.h)) } else { (self.x, self.y, LANE_HEAD.min(self.w), self.h) })
    }
    /// The partition at a distance along the swimlane.
    pub fn partition_at(&self, along: f32) -> usize {
        let spans = self.partition_spans();
        spans.iter().rposition(|(at, _)| *at <= along).unwrap_or(0)
    }
    /// Give a swimlane from before partitions its partition list (its name becomes the
    /// partition's) and make every size the one shown.
    pub fn normalize_partitions(&mut self) {
        if !self.kind.is_swimlane() {
            return;
        }
        let mut v = self.lane_partitions();
        if self.partitions.is_none() {
            self.name.clear();
        }
        for (p, (_, len)) in v.iter_mut().zip(self.partition_spans()) {
            p.size = len;
        }
        self.partitions = Some(v);
    }
    /// Insert a partition after partition `after` (the swimlane grows by its size). Returns
    /// where it starts along the swimlane and its size.
    pub fn add_partition(&mut self, after: usize) -> (f32, f32) {
        self.normalize_partitions();
        let mut v = self.partitions.clone().unwrap_or_default();
        let i = after.min(v.len().saturating_sub(1)) + 1;
        let size = if self.lane_vertical() { 200.0 } else { 150.0 };
        let base = if self.kind == ShapeKind::RoadmapBoard { "Lane" } else { "Partition" };
        let mut k = 1;
        let name = loop {
            let c = if k == 1 { base.to_string() } else { format!("{base}{k}") };
            if !v.iter().any(|p| p.name == c) {
                break c;
            }
            k += 1;
        };
        let at: f32 = v.iter().take(i).map(|p| p.size).sum();
        v.insert(i.min(v.len()), Partition { name, size });
        if self.lane_vertical() {
            self.w += size;
        } else {
            self.h += size;
        }
        self.partitions = Some(v);
        (at, size)
    }
    /// Take partition `idx` away (the swimlane shrinks by its size; the last one stays).
    /// Returns where it started along the swimlane and its size.
    pub fn remove_partition(&mut self, idx: usize) -> Option<(f32, f32)> {
        if self.lane_partitions().len() < 2 {
            return None;
        }
        self.normalize_partitions();
        let mut v = self.partitions.clone().unwrap_or_default();
        let idx = idx.min(v.len() - 1);
        let at: f32 = v.iter().take(idx).map(|p| p.size).sum();
        let size = v.remove(idx).size;
        if self.lane_vertical() {
            self.w = (self.w - size).max(PART_MIN);
        } else {
            self.h = (self.h - size).max(PART_MIN);
        }
        self.partitions = Some(v);
        Some((at, size))
    }
    /// Move the line between partitions `idx` and `idx + 1` to a distance along the
    /// swimlane; the two partitions share their room (each at least PART_MIN).
    pub fn set_partition_edge(&mut self, idx: usize, along: f32) {
        let spans = self.partition_spans();
        if idx + 1 >= spans.len() {
            return;
        }
        self.normalize_partitions();
        let start = spans[idx].0;
        let end = spans[idx + 1].0 + spans[idx + 1].1;
        let new = (along - start).clamp(PART_MIN, (end - start - PART_MIN).max(PART_MIN));
        if let Some(v) = self.partitions.as_mut() {
            v[idx].size = new;
            v[idx + 1].size = end - start - new;
        }
    }
    pub fn contains_rect(&self, o: &Shape) -> bool {
        o.x >= self.x && o.y >= self.y && o.x + o.w <= self.x + self.w && o.y + o.h <= self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Connector {
    pub id: u64,
    pub kind: ConnKind,
    pub from: u64,
    pub to: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub from_label: String,
    #[serde(default)]
    pub to_label: String,
    /// Vertical position of a sequence-diagram message (diagram units).
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub documentation: String,
    /// Bend points of the line, in diagram units (empty = straight line).
    #[serde(default)]
    pub points: Vec<(f32, f32)>,
    /// Navigability arrow at the source end (associations).
    #[serde(default)]
    pub arrow_start: bool,
    /// Navigability arrow at the target end (associations).
    #[serde(default)]
    pub arrow_end: bool,
    /// Line style, original codes: 0 rectilinear, 1 oblique, 2 curve, 3 follow diagram,
    /// 4 round oblique, 5 round rectilinear (vpplatform.jar v.bjl.u).
    #[serde(default = "style_follow")]
    pub style: u8,
    /// Navigability of the source / target end: 1 True, 2 False, 0 Unspecified
    /// (vpplatform.jar v.bzg.an); default True (v.ddg.r field Oa).
    #[serde(default = "nav_default")]
    pub nav_from: u8,
    #[serde(default = "nav_default")]
    pub nav_to: u8,
    /// A sequence number typed by the user (used when numbering is Manual).
    #[serde(default)]
    pub seq_no: String,
    /// Where the name label was dragged to (offset from the middle of the line).
    #[serde(default)]
    pub label_offset: (f32, f32),
    /// Where the line meets its source / target shape, as a fraction of the shape's width
    /// and height (a point on its outline). None: chosen automatically.
    #[serde(default)]
    pub from_anchor: Option<(f32, f32)>,
    #[serde(default)]
    pub to_anchor: Option<(f32, f32)>,
    /// Where the source / target end labels were dragged to (offset from their usual place).
    #[serde(default, skip_serializing_if = "zero_pair")]
    pub from_label_offset: (f32, f32),
    #[serde(default, skip_serializing_if = "zero_pair")]
    pub to_label_offset: (f32, f32),
    /// Line colour (RGBA) chosen by the user; None draws it in the diagram's line colour.
    /// Files from before it existed have none; left out of the file when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_color: Option<[u8; 4]>,
    /// Line width in diagram units (at 100% zoom); None is the usual width (`LINE_WIDTH`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<f32>,
    /// Font family of the line's labels (None = the diagram's font); files from before it
    /// read as None.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Colour of the line's labels (None = the usual text colour).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_color: Option<[u8; 4]>,
    /// Draw the line's labels in bold.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
}

/// A line's usual width (diagram units) and the range the Properties pane offers.
pub const LINE_WIDTH: f32 = 1.2;
pub const LINE_WIDTH_RANGE: std::ops::RangeInclusive<f32> = 0.5..=8.0;
/// The seven widths the Properties pane offers; the second is the usual width (saved as none).
pub const LINE_WIDTHS: [f32; 7] = [0.5, LINE_WIDTH, 2.0, 3.0, 4.0, 5.5, 7.0];

/// A tagged value: a name with an optional value. `None` is a bare name ("author"), while
/// `Some("")` is a name with "=" but nothing after it yet, so typed text comes back unchanged.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct TaggedValue {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl TaggedValue {
    /// How it is drawn: "name = value", or the name alone.
    pub fn display(&self) -> String {
        match &self.value {
            Some(v) => format!("{} = {}", self.name, v),
            None => self.name.clone(),
        }
    }

    /// Spaces trimmed from the name and the value.
    pub fn trimmed(&self) -> TaggedValue {
        TaggedValue { name: self.name.trim().to_string(), value: self.value.as_ref().map(|v| v.trim().to_string()) }
    }
}

/// Tagged values from text with one "name=value" per line (split at the first "=").
pub fn tagged_values_from_text(text: &str) -> Vec<TaggedValue> {
    if text.is_empty() {
        return vec![];
    }
    text.split('\n')
        .map(|l| match l.split_once('=') {
            Some((n, v)) => TaggedValue { name: n.to_string(), value: Some(v.to_string()) },
            None => TaggedValue { name: l.to_string(), value: None },
        })
        .collect()
}

/// The text `tagged_values_from_text` reads back into the same list.
pub fn tagged_values_to_text(tv: &[TaggedValue]) -> String {
    tv.iter()
        .map(|t| match &t.value {
            Some(v) => format!("{}={}", t.name, v),
            None => t.name.clone(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A shape's stereotypes on disk: one string (every file from before several were allowed, and
/// still what one or none is saved as, so older versions open them) or a list of strings.
mod stereotype_list {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(Option<String>),
        Many(Vec<String>),
    }

    pub fn serialize<S: Serializer>(v: &[String], s: S) -> Result<S::Ok, S::Error> {
        match v {
            [] => "".serialize(s),
            [one] => one.serialize(s),
            many => many.serialize(s),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
        Ok(match OneOrMany::deserialize(d)? {
            OneOrMany::One(s) => s.filter(|s| !s.trim().is_empty()).into_iter().collect(),
            OneOrMany::Many(v) => v,
        })
    }
}

fn zero_pair(v: &(f32, f32)) -> bool {
    *v == (0.0, 0.0)
}

pub const SEQ_NESTED_LEVEL: u8 = 0;
pub const SEQ_SINGLE_LEVEL: u8 = 1;

pub const NAV_UNSPECIFIED: u8 = 0;
pub const NAV_TRUE: u8 = 1;
pub const NAV_FALSE: u8 = 2;

fn style_follow() -> u8 {
    3
}
fn nav_default() -> u8 {
    NAV_TRUE
}
fn style_oblique() -> u8 {
    1
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Diagram {
    pub id: u64,
    pub name: String,
    pub kind: DiagramKind,
    pub shapes: Vec<Shape>,
    pub connectors: Vec<Connector>,
    #[serde(default)]
    pub documentation: String,
    /// The folder the diagram is kept in (None = the project root).
    #[serde(default)]
    pub folder: Option<u64>,
    /// Sequence numbers of this diagram; None follows the project (Project Options).
    /// Whether messages are numbered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_messages: Option<bool>,
    /// SEQ_NESTED_LEVEL or SEQ_SINGLE_LEVEL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_numbering: Option<u8>,
    /// false = automatic, true = manual (a number typed on a message wins).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manual_numbering: Option<bool>,
}

/// A folder for grouping diagrams; folders nest up to 3 levels.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Folder {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub parent: Option<u64>,
}

impl Diagram {
    pub fn shape(&self, id: u64) -> Option<&Shape> {
        self.shapes.iter().find(|s| s.id == id)
    }
    pub fn shape_mut(&mut self, id: u64) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|s| s.id == id)
    }
    pub fn conn_mut(&mut self, id: u64) -> Option<&mut Connector> {
        self.connectors.iter_mut().find(|c| c.id == id)
    }
    /// Messages are numbered: the diagram's own choice, else the project's.
    pub fn numbers_messages(&self, o: &ProjectOptions) -> bool {
        self.number_messages.unwrap_or(o.number_messages)
    }
    /// The sequence number format: the diagram's own choice, else the project's.
    pub fn numbering(&self, o: &ProjectOptions) -> u8 {
        self.sequence_numbering.unwrap_or(o.sequence_numbering)
    }
    /// Manual sequence numbers: the diagram's own choice, else the project's.
    pub fn manual(&self, o: &ProjectOptions) -> bool {
        self.manual_numbering.unwrap_or(o.manual_numbering)
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErdNotation {
    CrowsFoot,
    Multiplicity,
}

/// Per-project diagramming options (Window > Project Options).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProjectOptions {
    pub show_attributes: bool,
    pub show_operations: bool,
    pub show_stereotypes: bool,
    pub show_multiplicity: bool,
    pub number_messages: bool,
    pub erd_notation: ErdNotation,
    pub default_visibility: char,
    pub auto_fit_shapes: bool,
    /// Diagram connector style; DefaultConnectorStyle default 1 = Oblique (v.ddg.r field Hx).
    #[serde(default = "style_oblique")]
    pub connector_style: u8,
    /// sequenceNumbering, original codes (openapi IInteractionDiagramUIModel):
    /// 0 NESTED_LEVEL (default, v.cor.az.<init>), 1 SINGLE_LEVEL,
    /// 2 FRAME_BASED_NESTED_LEVEL, 3 FRAME_BASED_SINGLE_LEVEL (2 and 3 not offered here).
    #[serde(default)]
    pub sequence_numbering: u8,
    /// sequenceNumberHandling: false = AUTOMATIC (0, default), true = MANUAL (1).
    #[serde(default)]
    pub manual_numbering: bool,
    /// autoExtendActivations; default true (v.ddg.r field RR, read by jv()).
    #[serde(default = "yes")]
    pub auto_extend_activations: bool,
    /// Draw activation bars on lifelines.
    #[serde(default = "yes")]
    pub show_activations: bool,
    /// Canvas colour (the original's DefaultDiagramBackground is white).
    #[serde(default = "white")]
    pub diagram_background: [u8; 3],
    /// Fill of new shapes. White as the person asked; the original's default is
    /// RGB(122, 207, 245) (v.ddg.r DefaultShapeBackground).
    #[serde(default = "white")]
    pub shape_fill: [u8; 3],
    /// Text colour (the original's DefaultFontColor is black).
    #[serde(default = "black")]
    pub text_color: [u8; 3],
    /// Font family of the project's diagram text ("" = the application's diagram font).
    #[serde(default)]
    pub font: String,
}

fn white() -> [u8; 3] {
    [255, 255, 255]
}
fn black() -> [u8; 3] {
    [0, 0, 0]
}

fn yes() -> bool {
    true
}

impl Default for ProjectOptions {
    fn default() -> Self {
        ProjectOptions {
            show_attributes: true,
            show_operations: true,
            show_stereotypes: true,
            show_multiplicity: true,
            number_messages: true,
            erd_notation: ErdNotation::CrowsFoot,
            default_visibility: '-',
            auto_fit_shapes: true,
            connector_style: 1,
            sequence_numbering: SEQ_NESTED_LEVEL,
            manual_numbering: false,
            auto_extend_activations: true,
            show_activations: true,
            diagram_background: white(),
            shape_fill: white(),
            text_color: black(),
            font: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Project {
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    pub diagrams: Vec<Diagram>,
    #[serde(default)]
    pub folders: Vec<Folder>,
    #[serde(default)]
    pub options: ProjectOptions,
    pub next_id: u64,
    /// In a shared session (`collab`), the id ranges the session host gave this window, used
    /// before `next_id` so windows never hand out the same id. Not saved.
    #[serde(skip)]
    pub id_blocks: Vec<std::ops::Range<u64>>,
}

impl Project {
    pub fn new(name: &str) -> Self {
        Project {
            name: name.to_string(),
            author: String::new(),
            description: String::new(),
            diagrams: Vec::new(),
            folders: Vec::new(),
            options: ProjectOptions::default(),
            next_id: 1,
            id_blocks: Vec::new(),
        }
    }

    pub fn fresh_id(&mut self) -> u64 {
        while let Some(r) = self.id_blocks.first_mut() {
            if r.start < r.end {
                let id = r.start;
                r.start += 1;
                return id;
            }
            self.id_blocks.remove(0);
        }
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Ids still left in the blocks a session host gave this window.
    pub fn ids_left(&self) -> u64 {
        self.id_blocks.iter().map(|r| r.end.saturating_sub(r.start)).sum()
    }

    /// Set aside `n` ids for another window of a shared session: `fresh_id` here never
    /// returns them.
    pub fn grant_ids(&mut self, n: u64) -> std::ops::Range<u64> {
        let start = self.next_id;
        self.next_id += n;
        start..self.next_id
    }

    pub fn diagram(&self, id: u64) -> Option<&Diagram> {
        self.diagrams.iter().find(|d| d.id == id)
    }
    pub fn diagram_mut(&mut self, id: u64) -> Option<&mut Diagram> {
        self.diagrams.iter_mut().find(|d| d.id == id)
    }

    pub fn folder(&self, id: u64) -> Option<&Folder> {
        self.folders.iter().find(|f| f.id == id)
    }

    pub fn add_folder(&mut self, name: &str, parent: Option<u64>) -> u64 {
        let id = self.fresh_id();
        self.folders.push(Folder { id, name: name.to_string(), parent });
        id
    }

    /// Next default diagram name, e.g. "Class Diagram1".
    pub fn next_diagram_name(&self, kind: DiagramKind) -> String {
        let base = kind.label();
        let mut n = 1;
        loop {
            let name = format!("{base}{n}");
            if !self.diagrams.iter().any(|d| d.name == name) {
                return name;
            }
            n += 1;
        }
    }

    pub fn add_diagram(&mut self, kind: DiagramKind, name: Option<String>) -> u64 {
        let id = self.fresh_id();
        let name = name.unwrap_or_else(|| self.next_diagram_name(kind));
        self.diagrams.push(Diagram { id, name, kind, shapes: vec![], connectors: vec![], documentation: String::new(), folder: None, number_messages: None, sequence_numbering: None, manual_numbering: None });
        id
    }

    /// Make sure ids continue after the largest id in a loaded file.
    pub fn repair_ids(&mut self) {
        let mut max = self.folders.iter().map(|f| f.id).max().unwrap_or(0);
        for d in &self.diagrams {
            max = max.max(d.id);
            for s in &d.shapes {
                max = max.max(s.id).max(s.fold.as_ref().map(|f| f.max_id()).unwrap_or(0));
            }
            for c in &d.connectors {
                max = max.max(c.id);
            }
        }
        if self.next_id <= max {
            self.next_id = max + 1;
        }
    }

    /// The example project shown on first start: one small example of every diagram type.
    pub fn sample() -> Self {
        use ConnKind as C;
        use ShapeKind as S;
        let mut p = Project::new("Example");

        // 1. class diagram
        let mut b = Builder::new(&mut p, DiagramKind::Class, "Ordering");
        let customer = b.shape(S::Class, 40.0, 40.0, 150.0, "Customer", &["-name : String", "-email : String"], &["+placeOrder() : Order"]);
        let order = b.shape(S::Class, 320.0, 40.0, 160.0, "Order", &["-date : Date", "-status : OrderStatus"], &["+total() : double"]);
        let status = b.shape(S::Enumeration, 590.0, 40.0, 130.0, "OrderStatus", &["NEW", "PAID", "SHIPPED"], &[]);
        let line = b.shape(S::Class, 320.0, 260.0, 160.0, "OrderLine", &["-quantity : int"], &["+subtotal() : double"]);
        let payable = b.shape(S::Interface, 40.0, 260.0, 170.0, "Payable", &[], &["+pay(amount : double) : void"]);
        let product = b.shape(S::Class, 590.0, 260.0, 130.0, "Product", &["-name : String", "-price : double"], &[]);
        b.conn(C::Association, customer, order, "", "1", "0..*");
        b.conn(C::Composition, order, line, "", "1", "1..*");
        b.conn(C::Dependency, order, status, "", "", "");
        b.conn(C::Realization, order, payable, "", "", "");
        b.conn(C::Association, line, product, "", "*", "1");
        b.arrow_last();

        // 2. component diagram
        let mut b = Builder::new(&mut p, DiagramKind::Component, "Shop Components");
        let ui = b.shape(S::Component, 30.0, 90.0, 140.0, "Web UI", &[], &[]);
        // a component holding two components
        let svc = b.shape_h(S::Component, 300.0, 40.0, 280.0, 190.0, "Order Service");
        let api = b.shape_h(S::Component, 315.0, 100.0, 120.0, 60.0, "Order API");
        let logic = b.shape_h(S::Component, 450.0, 100.0, 115.0, 60.0, "Order Logic");
        // Web UI needs IOrder (socket), Order Service offers it (ball)
        let need = b.shape_h(S::RequiredInterface, 210.0, 107.0, 36.0, 36.0, "");
        let give = b.shape_h(S::ProvidedInterface, 216.0, 113.0, 24.0, 24.0, "IOrder");
        let pay = b.shape(S::Component, 300.0, 300.0, 170.0, "Payment Gateway", &[], &[]);
        let db = b.shape(S::Component, 630.0, 100.0, 120.0, "Database", &[], &[]);
        b.conn(C::Usage, ui, need, "", "", "");
        b.conn(C::Realization, api, give, "", "", "");
        b.conn(C::Usage, api, logic, "", "", "");
        b.conn(C::Dependency, svc, pay, "", "", "");
        b.conn_bent(C::Dependency, logic, db, &[(507.0, 60.0), (690.0, 60.0)]);

        // 3. deployment diagram
        let mut b = Builder::new(&mut p, DiagramKind::Deployment, "Shop Deployment");
        let pc = b.shape_h(S::Device, 30.0, 60.0, 200.0, 170.0, "Client PC");
        b.shape_h(S::ExecutionEnvironment, 45.0, 110.0, 160.0, 100.0, "Web Browser");
        let server = b.shape_h(S::Node, 300.0, 60.0, 250.0, 220.0, "Application Server");
        let comp = b.shape(S::Component, 320.0, 120.0, 190.0, "Order Service", &[], &[]);
        let war = b.shape(S::Artifact, 320.0, 205.0, 190.0, "shop.war", &[], &[]);
        let dbs = b.shape_h(S::Node, 300.0, 330.0, 250.0, 130.0, "Database Server");
        b.conn(C::Link, pc, server, "HTTPS", "", "");
        b.conn(C::Link, server, dbs, "JDBC", "", "");
        b.conn(C::Manifestation, war, comp, "", "", "");

        // 4. use case diagram
        let mut b = Builder::new(&mut p, DiagramKind::UseCase, "Shop Use Cases");
        let cust = b.shape_h(S::Actor, 40.0, 170.0, 40.0, 80.0, "Customer");
        b.shape_h(S::System, 150.0, 20.0, 380.0, 440.0, "Web Shop");
        let browse = b.shape_h(S::UseCase, 230.0, 70.0, 150.0, 60.0, "Browse Products");
        let place = b.shape_h(S::UseCase, 230.0, 180.0, 150.0, 60.0, "Place Order");
        let login = b.shape_h(S::UseCase, 360.0, 300.0, 140.0, 60.0, "Log In");
        let coupon = b.shape_h(S::UseCase, 180.0, 360.0, 150.0, 60.0, "Apply Coupon");
        let payuc = b.shape_h(S::UseCase, 370.0, 120.0, 130.0, 60.0, "Pay");
        let bank = b.shape_h(S::Actor, 620.0, 120.0, 40.0, 80.0, "Payment Service");
        b.conn(C::Association, cust, browse, "", "", "");
        b.conn(C::Association, cust, place, "", "", "");
        b.conn(C::Include, place, login, "", "", "");
        b.conn(C::Include, place, payuc, "", "", "");
        b.conn(C::Extend, coupon, place, "", "", "");
        b.conn(C::Association, payuc, bank, "", "", "");

        // 5. sequence diagram
        let mut b = Builder::new(&mut p, DiagramKind::Sequence, "Place Order");
        let a = b.shape_h(S::ActorLifeline, 30.0, 20.0, 90.0, 400.0, "Customer");
        let w = b.shape_h(S::Lifeline, 180.0, 20.0, 110.0, 400.0, ":WebUI");
        let o = b.shape_h(S::Lifeline, 350.0, 20.0, 130.0, 400.0, ":OrderService");
        let g = b.shape_h(S::Lifeline, 550.0, 20.0, 130.0, 400.0, ":PaymentGateway");
        b.shape_h(S::AltFragment, 300.0, 165.0, 420.0, 170.0, "amount > 0");
        b.msg(C::Message, a, w, 120.0, "placeOrder()");
        b.msg(C::Message, w, o, 150.0, "createOrder(items)");
        b.msg(C::Message, o, g, 215.0, "charge(amount)");
        let charge = b.last_conn();
        b.msg(C::ReturnMessage, g, o, 240.0, "ok");
        b.msg(C::AsyncMessage, o, o, 285.0, "sendReceipt()");
        b.msg(C::ReturnMessage, o, w, 350.0, "orderId");
        b.msg(C::ReturnMessage, w, a, 380.0, "confirmation");
        let note = b.shape_h(S::Note, 540.0, 440.0, 190.0, 46.0, "The payment is charged before the receipt is sent.");
        b.conn(C::Anchor, note, charge, "", "", "");

        // 6. state machine diagram
        let mut b = Builder::new(&mut p, DiagramKind::StateMachine, "Order States");
        let init = b.shape_h(S::Initial, 40.0, 138.0, 24.0, 24.0, "");
        let new = b.shape_h(S::State, 110.0, 120.0, 120.0, 60.0, "New");
        let paid = b.shape_h(S::State, 320.0, 120.0, 120.0, 60.0, "Paid");
        let shipped = b.shape_h(S::State, 530.0, 120.0, 120.0, 60.0, "Shipped");
        let fin = b.shape_h(S::Final, 680.0, 137.0, 26.0, 26.0, "");
        let cancelled = b.shape_h(S::State, 320.0, 290.0, 120.0, 60.0, "Cancelled");
        let fin2 = b.shape_h(S::Final, 367.0, 410.0, 26.0, 26.0, "");
        b.conn(C::Transition, init, new, "", "", "");
        b.conn(C::Transition, new, paid, "pay", "", "");
        b.conn(C::Transition, paid, shipped, "ship", "", "");
        b.conn(C::Transition, shipped, fin, "deliver", "", "");
        b.conn(C::Transition, new, cancelled, "cancel", "", "");
        b.conn(C::Transition, cancelled, fin2, "", "", "");

        // 7. activity diagram
        let mut b = Builder::new(&mut p, DiagramKind::Activity, "Checkout");
        let lane = b.shape_h(S::VerticalSwimlane, 30.0, 10.0, 540.0, 480.0, "");
        b.partitions(lane, &[("Customer", 270.0), ("Shop", 270.0)]);
        let i = b.shape_h(S::Initial, 153.0, 60.0, 24.0, 24.0, "");
        let choose = b.shape_h(S::Action, 95.0, 110.0, 140.0, 50.0, "Choose Products");
        let enter = b.shape_h(S::Action, 95.0, 200.0, 140.0, 50.0, "Enter Payment");
        let check = b.shape_h(S::Action, 365.0, 200.0, 140.0, 50.0, "Check Payment");
        let dec = b.shape_h(S::Decision, 419.0, 290.0, 32.0, 32.0, "");
        let ship = b.shape_h(S::Action, 365.0, 360.0, 140.0, 50.0, "Ship Order");
        let end = b.shape_h(S::ActivityFinal, 422.0, 445.0, 26.0, 26.0, "");
        b.conn(C::ControlFlow, i, choose, "", "", "");
        b.conn(C::ControlFlow, choose, enter, "", "", "");
        b.conn(C::ControlFlow, enter, check, "", "", "");
        b.conn(C::ControlFlow, check, dec, "", "", "");
        b.conn(C::ControlFlow, dec, ship, "[accepted]", "", "");
        b.conn(C::ControlFlow, dec, enter, "[declined]", "", "");
        b.conn(C::ControlFlow, ship, end, "", "", "");

        // 8. object diagram
        let mut b = Builder::new(&mut p, DiagramKind::Object, "Order Snapshot");
        let c1 = b.shape(S::Instance, 40.0, 60.0, 170.0, "kim : Customer", &["name = \"Kim\"", "email = \"kim@example.com\""], &[]);
        let o1 = b.shape(S::Instance, 320.0, 60.0, 160.0, "o42 : Order", &["status = PAID", "date = 2026-11-13"], &[]);
        let l1 = b.shape(S::Instance, 320.0, 260.0, 160.0, "l1 : OrderLine", &["quantity = 2"], &[]);
        let l2 = b.shape(S::Instance, 560.0, 260.0, 160.0, "l2 : OrderLine", &["quantity = 1"], &[]);
        b.conn(C::Link, c1, o1, "", "", "");
        b.conn(C::Link, o1, l1, "", "", "");
        b.conn(C::Link, o1, l2, "", "", "");

        // 9. package diagram
        let mut b = Builder::new(&mut p, DiagramKind::Package, "Layers");
        let pui = b.shape_h(S::Package, 40.0, 60.0, 160.0, 110.0, "ui");
        let pdom = b.shape_h(S::Package, 320.0, 60.0, 160.0, 110.0, "domain");
        let ppers = b.shape_h(S::Package, 320.0, 280.0, 160.0, 110.0, "persistence");
        let putil = b.shape_h(S::Package, 40.0, 280.0, 160.0, 110.0, "util");
        let pext = b.shape_h(S::Subsystem, 580.0, 60.0, 160.0, 110.0, "payment");
        b.conn(C::Dependency, pui, pdom, "", "", "");
        b.conn(C::Dependency, pdom, ppers, "", "", "");
        b.conn(C::Import, pui, putil, "", "", "");
        b.conn(C::Access, pdom, pext, "", "", "");

        // 10. entity relationship diagram
        let mut b = Builder::new(&mut p, DiagramKind::Erd, "Shop Database");
        let tc = b.shape(S::Entity, 40.0, 40.0, 190.0, "customer", &["PK id : integer", "name : varchar(100)", "email : varchar(255)"], &[]);
        let to = b.shape(S::Entity, 330.0, 40.0, 190.0, "orders", &["PK id : integer", "FK customer_id : integer", "order_date : date"], &[]);
        let tl = b.shape(S::Entity, 330.0, 260.0, 190.0, "order_line", &["PK id : integer", "FK order_id : integer", "FK product_id : integer", "quantity : integer"], &[]);
        let tp = b.shape(S::Entity, 40.0, 260.0, 190.0, "product", &["PK id : integer", "name : varchar(100)", "price : numeric(10,2)"], &[]);
        b.conn(C::OneToMany, tc, to, "", "", "");
        b.conn(C::OneToMany, to, tl, "", "", "");
        b.conn(C::OneToMany, tp, tl, "", "", "");

        // 11. network diagram
        let mut b = Builder::new(&mut p, DiagramKind::Network, "Office Network");
        let dmz = b.shape_h(S::NetworkZone, 330.0, 330.0, 300.0, 140.0, "DMZ");
        let web = b.shape_h(S::NetworkZone, 330.0, 520.0, 420.0, 150.0, "Web Servers");
        let lan = b.shape_h(S::NetworkZone, 20.0, 330.0, 270.0, 340.0, "Office LAN");
        let _ = (dmz, web, lan);
        let net = b.shape_h(S::Cloud, 380.0, 20.0, 130.0, 70.0, "Internet");
        let rt = b.shape_h(S::Router, 415.0, 130.0, 60.0, 44.0, "Edge Router");
        let fw = b.shape_h(S::Firewall, 415.0, 230.0, 60.0, 48.0, "Firewall");
        let waf = b.shape_h(S::WebFirewall, 370.0, 375.0, 60.0, 48.0, "WAF");
        let lb = b.shape_h(S::LoadBalancer, 520.0, 379.0, 64.0, 40.0, "LB");
        let w1 = b.shape_h(S::Server, 390.0, 565.0, 44.0, 64.0, "Web 1");
        let w2 = b.shape_h(S::Server, 520.0, 565.0, 44.0, 64.0, "Web 2");
        let sw = b.shape_h(S::Switch, 120.0, 380.0, 70.0, 34.0, "Switch");
        let pc = b.shape_h(S::Pc, 40.0, 470.0, 56.0, 50.0, "PC");
        let ap = b.shape_h(S::AccessPoint, 180.0, 470.0, 50.0, 40.0, "Wi-Fi AP");
        let lt = b.shape_h(S::Laptop, 120.0, 580.0, 60.0, 44.0, "Laptop");
        let ph = b.shape_h(S::Phone, 230.0, 575.0, 30.0, 52.0, "Phone");
        let db = b.shape_h(S::Database, 650.0, 568.0, 50.0, 58.0, "Orders DB");
        let _user = b.shape_h(S::Person, 48.0, 580.0, 40.0, 50.0, "Staff");
        b.conn(C::Link, net, rt, "", "", "");
        b.conn(C::Link, rt, fw, "", "", "");
        b.conn(C::Link, fw, waf, "", "", "");
        b.conn(C::Link, waf, lb, "", "", "");
        b.conn(C::Link, lb, w1, "", "", "");
        b.conn(C::Link, lb, w2, "", "", "");
        b.conn(C::Link, w2, db, "", "", "");
        b.conn(C::Link, fw, sw, "", "", "");
        b.conn(C::Link, sw, pc, "", "", "");
        b.conn(C::Link, sw, ap, "", "", "");
        b.conn(C::Wireless, ap, lt, "", "", "");
        b.conn(C::Wireless, ap, ph, "", "", "");

        // 12. mind map
        let mut b = Builder::new(&mut p, DiagramKind::MindMap, "Shop Ideas");
        let mc = b.shape_h(S::CentralTopic, 330.0, 228.0, 170.0, 64.0, "Online Shop");
        let m1 = b.shape_h(S::Topic, 560.0, 110.0, 120.0, 36.0, "Customers");
        let m2 = b.shape_h(S::Topic, 560.0, 300.0, 120.0, 36.0, "Products");
        let m3 = b.shape_h(S::Topic, 150.0, 150.0, 120.0, 36.0, "Payment");
        let m4 = b.shape_h(S::Topic, 150.0, 330.0, 120.0, 36.0, "Delivery");
        let m11 = b.shape_h(S::Topic, 730.0, 70.0, 120.0, 36.0, "Sign up");
        let m12 = b.shape_h(S::Topic, 730.0, 120.0, 120.0, 36.0, "Reviews");
        let m21 = b.shape_h(S::Topic, 730.0, 280.0, 120.0, 36.0, "Catalog");
        let m22 = b.shape_h(S::Topic, 730.0, 330.0, 120.0, 36.0, "Stock");
        let m31 = b.shape_h(S::Topic, -20.0, 120.0, 120.0, 36.0, "Card");
        let m32 = b.shape_h(S::Topic, -20.0, 170.0, 120.0, 36.0, "Bank transfer");
        for (a, z) in [(mc, m1), (mc, m2), (mc, m3), (mc, m4), (m1, m11), (m1, m12), (m2, m21), (m2, m22), (m3, m31), (m3, m32)] {
            b.conn(C::Branch, a, z, "", "", "");
        }

        let mut b = Builder::new(&mut p, DiagramKind::Timeline, "Release Plan");
        // 2020 to 2030 over 800 units: 80 a year
        let axis = b.push(S::TimeAxis, 0.0, 300.0, 800.0, 30.0, "Timeline", &["Jan 2021", "Jul 2021", "Jan 2022", "", "Jan 2023", "Jul 2023", "Jan 2024", "", "Jan 2025", "Jul 2025", "Jan 2026"], &[]);
        b.timeline(axis, Timeline { start: 2020.0, end: 2030.0, step: 1.0, style: AXIS_LINE, vertical: false });
        let ev = |b: &mut Builder, x: f32, y: f32, w: f32, name: &str, mark: u8| {
            let id = b.shape_h(S::TimeEvent, x, y, w, if name.contains('\n') { 48.0 } else { 34.0 }, name);
            b.timeline(id, Timeline { start: 0.0, end: 0.0, step: 0.0, style: mark, vertical: false });
            id
        };
        ev(&mut b, 40.0, 200.0, 130.0, "Project starts\nMarch 2021", MARK_FLAG);
        ev(&mut b, 150.0, 130.0, 130.0, "First prototype", MARK_DOT);
        ev(&mut b, 290.0, 220.0, 120.0, "Seed funding", MARK_FLAG);
        ev(&mut b, 390.0, 90.0, 140.0, "Public beta", MARK_DOT);
        let v1 = ev(&mut b, 560.0, 170.0, 120.0, "Version 1.0", MARK_FLAG);
        b.color(v1, [0xE5, 0x39, 0x35, 255]);
        ev(&mut b, 60.0, 420.0, 120.0, "Office opens", MARK_DOT);
        ev(&mut b, 260.0, 380.0, 140.0, "Team grows to 10", MARK_PIN);
        ev(&mut b, 560.0, 400.0, 130.0, "Mobile app", MARK_PIN);
        ev(&mut b, 680.0, 120.0, 120.0, "Launch", MARK_MILESTONE);

        let mut b = Builder::new(&mut p, DiagramKind::Relationship, "Case Board");
        use crate::picture::portrait;
        let family = b.shape_h(S::RelGroup, 0.0, 0.0, 340.0, 390.0, "Victim's family");
        let victim = b.shape_h(S::RelCircle, 40.0, 60.0, 90.0, 90.0, "Daniel Hart\n(victim)");
        b.picture(victim, portrait([214, 226, 240], [70, 50, 40], [60, 80, 120]));
        let wife = b.shape_h(S::RelRounded, 40.0, 250.0, 90.0, 90.0, "Clara Hart\nwife");
        b.picture(wife, portrait([246, 222, 222], [150, 90, 40], [170, 60, 80]));
        let brother = b.shape_h(S::RelBox, 190.0, 160.0, 130.0, 50.0, "Owen Hart\nbrother");
        let firm = b.shape_h(S::RelGroup, 460.0, 20.0, 240.0, 190.0, "Lane & Co.");
        b.fill(firm, [226, 240, 226, 255]);
        let partner = b.shape_h(S::RelRounded, 500.0, 80.0, 160.0, 50.0, "Victor Lane\nbusiness partner");
        let secretary = b.shape_h(S::RelBox, 500.0, 150.0, 160.0, 46.0, "Mia Cole\nsecretary");
        let stranger = b.shape_h(S::RelCircle, 480.0, 250.0, 90.0, 90.0, "Unknown\nman");
        b.border(stranger, BORDER_DASHED, [0xE5, 0x39, 0x35, 255]);
        let neighbour = b.shape_h(S::RelBox, 680.0, 272.0, 140.0, 46.0, "Neighbour\n(witness)");
        let _ = (family, firm);
        b.conn(C::RelLine, wife, victim, "married", "", "");
        b.conn(C::RelArrow, brother, victim, "owes money", "", "");
        b.conn(C::RelTwoWay, partner, victim, "business rivals", "", "");
        b.conn(C::RelArrow, secretary, partner, "works for", "", "");
        b.conn(C::RelDashedArrow, neighbour, stranger, "saw him at night", "", "");
        b.conn(C::RelDashed, stranger, wife, "affair?", "", "");

        // a swimlane roadmap: four lanes over the months from July, items coloured by status
        let mut b = Builder::new(&mut p, DiagramKind::Roadmap, "Product Roadmap");
        let months = ["7", "8", "9", "10", "11", "12", "1", "2", "3", "4", "5"];
        let col = 80.0;
        let board_w = col * months.len() as f32 + ROAD_LABEL_W;
        let board = b.shape_h(S::RoadmapBoard, 0.0, 0.0, board_w, 600.0, "");
        b.partitions(board, &[("Payments", 130.0), ("Partner features", 170.0), ("Compliance", 130.0), ("Shop & ads", 170.0)]);
        b.attrs(board, &months);
        let (planned, unclear, risk, done) = ([255, 240, 40, 255], [252, 228, 214, 255], [229, 57, 53, 255], [214, 232, 248, 255]);
        let item = |b: &mut Builder, c0: f32, c1: f32, y: f32, name: &str, fill: Option<[u8; 4]>| {
            let id = b.shape_h(S::RoadmapItem, c0 * col, y, (c1 - c0) * col, if name.contains('\n') { 40.0 } else { 26.0 }, name);
            if let Some(f) = fill {
                b.fill(id, f);
            }
            id
        };
        item(&mut b, 0.1, 1.2, 28.0, "Simple checkout", Some(done));
        item(&mut b, 2.8, 6.6, 28.0, "Gift cards", Some(unclear));
        item(&mut b, 0.2, 4.0, 66.0, "Card wallet", Some(planned));
        item(&mut b, 0.4, 2.8, 150.0, "Self check (partners)", Some(unclear));
        item(&mut b, 1.1, 3.0, 192.0, "Chatbot pilot", None);
        item(&mut b, 3.1, 4.6, 192.0, "Chatbot beta", Some(planned));
        item(&mut b, 1.6, 3.3, 236.0, "Push receipts\nread checks", Some(planned));
        item(&mut b, 3.4, 4.8, 236.0, "Card payment\nflow rework", Some(unclear));
        item(&mut b, 0.0, 5.6, 316.0, "Data portability", None);
        item(&mut b, 0.0, 1.5, 350.0, "Audit preparation", None);
        item(&mut b, 1.6, 4.6, 350.0, "Audit review", Some(planned));
        item(&mut b, 4.7, 7.8, 384.0, "E-billing review", Some(risk));
        item(&mut b, 0.0, 1.6, 448.0, "Returns", None);
        item(&mut b, 1.7, 3.6, 448.0, "Seller approval", Some(planned));
        item(&mut b, 3.8, 5.6, 448.0, "Exchanges", Some(planned));
        item(&mut b, 0.3, 1.5, 488.0, "New benefits", None);
        item(&mut b, 1.9, 3.6, 488.0, "Image CDN", None);
        item(&mut b, 0.6, 2.0, 530.0, "Coupon shop", Some(done));
        item(&mut b, 2.2, 3.5, 530.0, "Point park", Some(unclear));
        let legend = b.shape_h(S::RoadmapLegend, board_w + 24.0, 0.0, 150.0, 104.0, "");
        b.attrs(legend, &ROAD_STATUSES.map(|(n, _)| n));
        if let Some(l) = b.p.diagram_mut(b.did).unwrap().shape_mut(legend) {
            l.legend_colors = road_default_legend_colors();
        }
        let group = b.shape_h(S::RoadmapGroup, board_w + 14.0, 300.0, 170.0, 230.0, "Candidates");
        let _ = group;
        let cand = |b: &mut Builder, y: f32, name: &str| {
            let id = b.shape_h(S::RoadmapItem, board_w + 26.0, y, 146.0, 40.0, name);
            b.fill(id, unclear);
        };
        cand(&mut b, 340.0, "Archive storage\n(old data)");
        cand(&mut b, 392.0, "Drop legacy cache");
        cand(&mut b, 444.0, "Upgrade relay\nservice");
        let note = b.shape_h(S::Text, board_w + 20.0, 548.0, 170.0, 24.0, "2026-07-01 version");
        let _ = note;

        // folders: the diagrams grouped the way a team might organise them
        let req = p.add_folder("0-Requirements", None);
        let arch = p.add_folder("1-Architecture", None);
        let design = p.add_folder("2-Design", None);
        let behavior = p.add_folder("2.1-Behavior", Some(design));
        let db = p.add_folder("3-Database", None);
        let plan = [design, arch, arch, req, behavior, behavior, behavior, design, arch, db, arch, req, req, req, req];
        for (d, f) in p.diagrams.iter_mut().zip(plan) {
            d.folder = Some(f);
        }

        p
    }
}

/// Helper for building the example diagrams.
struct Builder<'a> {
    p: &'a mut Project,
    did: u64,
}

impl<'a> Builder<'a> {
    fn new(p: &'a mut Project, kind: DiagramKind, name: &str) -> Self {
        let did = p.add_diagram(kind, Some(name.to_string()));
        Builder { p, did }
    }

    fn push(&mut self, kind: ShapeKind, x: f32, y: f32, w: f32, h: f32, name: &str, attrs: &[&str], ops: &[&str]) -> u64 {
        let id = self.p.fresh_id();
        let d = self.p.diagram_mut(self.did).unwrap();
        d.shapes.push(Shape {
            name: name.to_string(),
            attributes: attrs.iter().map(|s| s.to_string()).collect(),
            operations: ops.iter().map(|s| s.to_string()).collect(),
            ..Shape::new(id, kind, x, y, w, h)
        });
        id
    }

    fn shape(&mut self, kind: ShapeKind, x: f32, y: f32, w: f32, name: &str, attrs: &[&str], ops: &[&str]) -> u64 {
        let (_, h) = kind.default_size();
        self.push(kind, x, y, w, h, name, attrs, ops)
    }

    fn shape_h(&mut self, kind: ShapeKind, x: f32, y: f32, w: f32, h: f32, name: &str) -> u64 {
        self.push(kind, x, y, w, h, name, &[], &[])
    }

    fn timeline(&mut self, id: u64, t: Timeline) {
        if let Some(s) = self.p.diagram_mut(self.did).unwrap().shape_mut(id) {
            s.timeline = Some(t);
        }
    }

    fn picture(&mut self, id: u64, data: String) {
        if let Some(s) = self.p.diagram_mut(self.did).unwrap().shape_mut(id) {
            s.image = Some(data);
        }
    }

    fn fill(&mut self, id: u64, c: [u8; 4]) {
        if let Some(s) = self.p.diagram_mut(self.did).unwrap().shape_mut(id) {
            s.fill = Some(c);
        }
    }

    fn border(&mut self, id: u64, style: u8, c: [u8; 4]) {
        if let Some(s) = self.p.diagram_mut(self.did).unwrap().shape_mut(id) {
            s.border_style = Some(style);
            s.border_color = Some(c);
        }
    }

    fn color(&mut self, id: u64, c: [u8; 4]) {
        if let Some(s) = self.p.diagram_mut(self.did).unwrap().shape_mut(id) {
            s.border_color = Some(c);
        }
    }

    fn attrs(&mut self, id: u64, v: &[&str]) {
        if let Some(s) = self.p.diagram_mut(self.did).unwrap().shape_mut(id) {
            s.attributes = v.iter().map(|t| t.to_string()).collect();
        }
    }

    fn partitions(&mut self, id: u64, parts: &[(&str, f32)]) {
        if let Some(s) = self.p.diagram_mut(self.did).unwrap().shape_mut(id) {
            s.partitions = Some(parts.iter().map(|(n, w)| Partition { name: n.to_string(), size: *w }).collect());
        }
    }

    fn conn(&mut self, kind: ConnKind, from: u64, to: u64, name: &str, fl: &str, tl: &str) {
        self.msg_full(kind, from, to, 0.0, name, fl, tl);
    }

    fn last_conn(&mut self) -> u64 {
        self.p.diagram_mut(self.did).unwrap().connectors.last().map(|c| c.id).unwrap_or(0)
    }

    fn conn_bent(&mut self, kind: ConnKind, from: u64, to: u64, points: &[(f32, f32)]) {
        self.conn(kind, from, to, "", "", "");
        if let Some(c) = self.p.diagram_mut(self.did).unwrap().connectors.last_mut() {
            c.points = points.to_vec();
        }
    }

    /// Make the last connector navigable only toward its target (an arrow there).
    fn arrow_last(&mut self) {
        if let Some(c) = self.p.diagram_mut(self.did).unwrap().connectors.last_mut() {
            c.nav_to = NAV_TRUE;
            c.nav_from = NAV_UNSPECIFIED;
        }
    }

    fn msg(&mut self, kind: ConnKind, from: u64, to: u64, y: f32, name: &str) {
        self.msg_full(kind, from, to, y, name, "", "");
    }

    fn msg_full(&mut self, kind: ConnKind, from: u64, to: u64, y: f32, name: &str, fl: &str, tl: &str) {
        let id = self.p.fresh_id();
        self.p.diagram_mut(self.did).unwrap().connectors.push(Connector {
            id,
            kind,
            from,
            to,
            name: name.to_string(),
            from_label: fl.to_string(),
            to_label: tl.to_string(),
            y,
            documentation: String::new(),
            points: vec![],
            arrow_start: false,
            arrow_end: false,
            style: 3,
            nav_from: NAV_TRUE,
            nav_to: NAV_TRUE,
            seq_no: String::new(),
            from_label_offset: (0.0, 0.0),
            to_label_offset: (0.0, 0.0),
            line_color: None,
            line_width: None,
            font: None,
            text_color: None,
            bold: false,
            label_offset: (0.0, 0.0),
            from_anchor: None,
            to_anchor: None,
        });
    }
}

/// When a line is drawn between two side-by-side (or stacked) boxes and the drag starts
/// away from the middle of the box, the line runs straight across at that height (or
/// position): both ends are fixed there. Starting near the middle leaves the ends free.
pub fn press_lane(a: &Shape, b: &Shape, press: (f32, f32)) -> Option<((f32, f32), (f32, f32))> {
    let boxy = |s: &Shape| s.kind.is_network_device() || !(s.kind.is_pseudo() || matches!(s.kind, ShapeKind::UseCase | ShapeKind::Collaboration | ShapeKind::RelCircle | ShapeKind::Choice | ShapeKind::Decision | ShapeKind::Merge));
    if !boxy(a) || !boxy(b) {
        return None;
    }
    if a.x + a.w <= b.x || b.x + b.w <= a.x {
        let (lo, hi) = (a.y.max(b.y), (a.y + a.h).min(b.y + b.h));
        if hi - lo < 8.0 || (press.1 - (a.y + a.h / 2.0)).abs() < a.h * 0.15 {
            return None;
        }
        let y = press.1.clamp(lo + 3.0, hi - 3.0);
        let a_left = a.x + a.w <= b.x;
        return Some(((if a_left { 1.0 } else { 0.0 }, (y - a.y) / a.h), (if a_left { 0.0 } else { 1.0 }, (y - b.y) / b.h)));
    }
    if a.y + a.h <= b.y || b.y + b.h <= a.y {
        let (lo, hi) = (a.x.max(b.x), (a.x + a.w).min(b.x + b.w));
        if hi - lo < 8.0 || (press.0 - (a.x + a.w / 2.0)).abs() < a.w * 0.15 {
            return None;
        }
        let x = press.0.clamp(lo + 3.0, hi - 3.0);
        let a_top = a.y + a.h <= b.y;
        return Some((((x - a.x) / a.w, if a_top { 1.0 } else { 0.0 }), ((x - b.x) / b.w, if a_top { 0.0 } else { 1.0 })));
    }
    None
}

/// Shapes that ports attach to.
pub fn takes_ports(k: ShapeKind) -> bool {
    matches!(k, ShapeKind::Component | ShapeKind::Node | ShapeKind::Device | ShapeKind::ExecutionEnvironment | ShapeKind::Class | ShapeKind::Instance)
}

/// Ports sitting on (or inside) a shape's outline: their centre is within half a port of it.
pub fn attached_ports(d: &Diagram, owner: &Shape) -> Vec<u64> {
    if !takes_ports(owner.kind) {
        return vec![];
    }
    d.shapes
        .iter()
        .filter(|p| p.kind == ShapeKind::Port && p.id != owner.id)
        .filter(|p| {
            let (cx, cy) = p.center();
            let m = p.w.max(p.h) / 2.0 + 2.0;
            cx >= owner.x - m && cx <= owner.x + owner.w + m && cy >= owner.y - m && cy <= owner.y + owner.h + m
        })
        .map(|p| p.id)
        .collect()
}

pub fn is_interface_end(k: ShapeKind) -> bool {
    matches!(k, ShapeKind::ProvidedInterface | ShapeKind::RequiredInterface)
}

pub fn opposite_interface(a: ShapeKind, b: ShapeKind) -> bool {
    is_interface_end(a) && is_interface_end(b) && a != b
}

/// A provided interface (ball) and a required interface (socket) whose centres sit on each
/// other are joined: the ball rests in the socket and they move as one.
pub fn joined_interfaces(d: &Diagram, s: &Shape) -> Vec<u64> {
    if !is_interface_end(s.kind) {
        return vec![];
    }
    let (cx, cy) = s.center();
    d.shapes
        .iter()
        .filter(|o| o.id != s.id && opposite_interface(s.kind, o.kind))
        .filter(|o| {
            let (ox, oy) = o.center();
            (ox - cx).abs() <= 1.5 && (oy - cy).abs() <= 1.5
        })
        .map(|o| o.id)
        .collect()
}

/// The smallest port-taking shape near a port (its outline within 12 px of the port centre).
pub fn port_owner(d: &Diagram, port: &Shape) -> Option<u64> {
    let (cx, cy) = port.center();
    d.shapes
        .iter()
        .filter(|s| takes_ports(s.kind) && s.id != port.id)
        .filter(|s| cx >= s.x - 12.0 && cx <= s.x + s.w + 12.0 && cy >= s.y - 12.0 && cy <= s.y + s.h + 12.0)
        .min_by(|a, b| (a.w * a.h).partial_cmp(&(b.w * b.h)).unwrap_or(std::cmp::Ordering::Equal))
        .map(|s| s.id)
}

/// Put a port's centre on the nearest edge of its owner.
pub fn snap_port(port: &mut Shape, owner: &Shape) {
    let (cx, cy) = port.center();
    let x = cx.clamp(owner.x, owner.x + owner.w);
    let y = cy.clamp(owner.y, owner.y + owner.h);
    let dl = (x - owner.x).abs();
    let dr = (owner.x + owner.w - x).abs();
    let dt = (y - owner.y).abs();
    let db = (owner.y + owner.h - y).abs();
    let m = dl.min(dr).min(dt).min(db);
    let (nx, ny) = if m == dl {
        (owner.x, y)
    } else if m == dr {
        (owner.x + owner.w, y)
    } else if m == dt {
        (x, owner.y)
    } else {
        (x, owner.y + owner.h)
    };
    port.x = nx - port.w / 2.0;
    port.y = ny - port.h / 2.0;
}

/// Move a section line of an alternative fragment to height `ny` (diagram units), keeping it
/// 20 below the line above (or below the fragment's tab) and 20 above the line below (10 above
/// the bottom for the last).
pub fn set_divider(s: &mut Shape, idx: usize, ny: f32) {
    let mut v = s.alt_dividers();
    if idx < v.len() {
        let lo = if idx == 0 { ALT_HEAD } else { v[idx - 1].y + 20.0 };
        let hi = if idx + 1 < v.len() { v[idx + 1].y - 20.0 } else { s.h - 10.0 };
        v[idx].y = (ny - s.y).clamp(lo, hi.max(lo));
        s.dividers = Some(v);
    }
}

/// Move what stands inside a swimlane (as it was before a change) beyond a distance along it
/// by `delta`: shapes whose middle is past it and bend points past it.
pub fn shift_lane_contents(dm: &mut Diagram, lane: &Shape, from: f32, delta: f32) {
    let vertical = lane.kind == ShapeKind::VerticalSwimlane;
    let cut = if vertical { lane.x + from } else { lane.y + from };
    let inside = |x: f32, y: f32| x >= lane.x && x <= lane.x + lane.w && y >= lane.y && y <= lane.y + lane.h;
    let beyond = |x: f32, y: f32| if vertical { x >= cut } else { y >= cut };
    for s in dm.shapes.iter_mut().filter(|s| s.id != lane.id && !s.kind.is_swimlane()) {
        let (cx, cy) = s.center();
        if inside(cx, cy) && beyond(cx, cy) {
            if vertical {
                s.x += delta;
            } else {
                s.y += delta;
            }
        }
    }
    for c in dm.connectors.iter_mut() {
        for q in c.points.iter_mut() {
            if inside(q.0, q.1) && beyond(q.0, q.1) {
                if vertical {
                    q.0 += delta;
                } else {
                    q.1 += delta;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roadmap_legend_entries() {
        // a legend from before its colours could be changed: the five statuses
        let mut s = Shape::new(1, ShapeKind::RoadmapLegend, 0.0, 0.0, 150.0, 104.0);
        s.attributes = vec!["a".into(), "b".into()];
        let e = legend_entries(&s);
        assert_eq!(e.len(), 5);
        assert_eq!(e[0], ("a".to_string(), [255, 255, 255]));
        assert_eq!(e[2].0, "");
        assert_eq!(road_status(None, &e.iter().map(|(_, c)| *c).collect::<Vec<_>>()), Some(0));
        // set entries, kept within one to ten
        set_legend_entries(&mut s, &[("x".into(), [1, 2, 3])]);
        assert_eq!(legend_entries(&s), vec![("x".to_string(), [1, 2, 3])]);
        s.legend_colors = vec![[9, 9, 9, 255]; 12];
        assert_eq!(legend_entries(&s).len(), ROAD_LEGEND_MAX);
        assert_eq!(road_status(Some([9, 9, 9, 255]), &[[1, 1, 1], [9, 9, 9]]), Some(1));
    }

    #[test]
    fn stereotypes_read_old_files_and_save_one_as_a_string() {
        let read = |st: serde_json::Value| {
            let mut v = serde_json::to_value(Shape::new(1, ShapeKind::Class, 0.0, 0.0, 100.0, 60.0)).unwrap();
            v["stereotype"] = st;
            serde_json::from_value::<Shape>(v).unwrap().stereotypes
        };
        // files from before several stereotypes were allowed
        assert_eq!(read(serde_json::json!("entity")), vec!["entity"]);
        assert_eq!(read(serde_json::json!("")), Vec::<String>::new());
        assert_eq!(read(serde_json::Value::Null), Vec::<String>::new());
        assert_eq!(read(serde_json::json!(["entity", "table"])), vec!["entity", "table"]);
        let mut v = serde_json::to_value(Shape::new(1, ShapeKind::Class, 0.0, 0.0, 100.0, 60.0)).unwrap();
        v.as_object_mut().unwrap().remove("stereotype");
        assert!(serde_json::from_value::<Shape>(v).unwrap().stereotypes.is_empty());
        // none or one is still saved as a string, so older versions open the file
        let mut s = Shape::new(1, ShapeKind::Class, 0.0, 0.0, 100.0, 60.0);
        assert_eq!(serde_json::to_value(&s).unwrap()["stereotype"], serde_json::json!(""));
        s.stereotypes = vec!["entity".into()];
        assert_eq!(serde_json::to_value(&s).unwrap()["stereotype"], serde_json::json!("entity"));
        s.stereotypes = vec!["entity".into(), "table".into()];
        assert_eq!(serde_json::to_value(&s).unwrap()["stereotype"], serde_json::json!(["entity", "table"]));
    }

    #[test]
    fn line_colour_and_width_read_old_files() {
        // a line as files from before line colour and width were saved
        let old = serde_json::json!({"id": 7, "kind": "Association", "from": 1, "to": 2, "name": "owns"});
        let c: Connector = serde_json::from_value(old).unwrap();
        assert_eq!((c.line_color, c.line_width), (None, None));
        // unset, they stay out of the file, so older versions open it unchanged
        let v = serde_json::to_value(&c).unwrap();
        assert!(v.get("line_color").is_none() && v.get("line_width").is_none());
        // set, they come back
        let mut c = c;
        c.line_color = Some([200, 30, 40, 255]);
        c.line_width = Some(3.5);
        let back: Connector = serde_json::from_value(serde_json::to_value(&c).unwrap()).unwrap();
        assert_eq!((back.line_color, back.line_width), (Some([200, 30, 40, 255]), Some(3.5)));
    }

    #[test]
    fn tagged_values_text_round_trips() {
        for text in ["", "author=kim", "author=\nversion", "a=b=c\n\n x = y "] {
            assert_eq!(tagged_values_to_text(&tagged_values_from_text(text)), text);
        }
        let tv = tagged_values_from_text("author=kim\nfinal\nnote=a=b");
        assert_eq!(tv[0], TaggedValue { name: "author".into(), value: Some("kim".into()) });
        assert_eq!(tv[1], TaggedValue { name: "final".into(), value: None });
        assert_eq!(tv[2].value.as_deref(), Some("a=b"));
        assert_eq!(tv[0].display(), "author = kim");
        assert_eq!(tv[1].display(), "final");
    }

    #[test]
    fn tagged_values_are_left_out_of_files_when_empty() {
        let mut s = Shape::new(1, ShapeKind::Class, 0.0, 0.0, 100.0, 60.0);
        assert!(serde_json::to_value(&s).unwrap().get("tagged_values").is_none());
        s.tagged_values = tagged_values_from_text("author=kim\nfinal");
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(v["tagged_values"], serde_json::json!([{ "name": "author", "value": "kim" }, { "name": "final" }]));
        assert_eq!(serde_json::from_value::<Shape>(v).unwrap(), s);
    }

    #[test]
    fn timeline_events_drop_to_their_axis() {
        let mut d = diagram(DiagramKind::Timeline, vec![]);
        let mut axis = Shape::new(1, ShapeKind::TimeAxis, 0.0, 100.0, 800.0, 30.0);
        axis.timeline = Some(Timeline { start: 2020.0, end: 2030.0, step: 1.0, style: AXIS_LINE, vertical: false });
        d.shapes.push(axis.clone());
        // a dot above the axis: from its bottom centre to the axis line
        d.shapes.push(Shape::new(2, ShapeKind::TimeEvent, 100.0, 20.0, 100.0, 30.0));
        assert_eq!(timeline_stem(&d, &d.shapes[1]), Some(((150.0, 115.0), (150.0, 50.0), true)));
        // a flag below a band: from its left edge, from the band's bottom to the event's bottom
        let mut flag = Shape::new(3, ShapeKind::TimeEvent, 300.0, 200.0, 100.0, 30.0);
        flag.timeline = Some(Timeline { start: 0.0, end: 0.0, step: 0.0, style: MARK_FLAG, vertical: false });
        d.shapes.push(flag);
        d.shapes[0].timeline = Some(Timeline { style: AXIS_BAND, ..axis.timeline.unwrap() });
        assert_eq!(timeline_stem(&d, &d.shapes[2]), Some(((300.0, 130.0), (300.0, 230.0), false)));
        // past the axis's end: no line
        d.shapes.push(Shape::new(4, ShapeKind::TimeEvent, 900.0, 20.0, 100.0, 30.0));
        assert_eq!(timeline_stem(&d, &d.shapes[3]), None);
    }

    #[test]
    fn turning_an_axis_carries_its_events() {
        let mut d = diagram(DiagramKind::Timeline, vec![]);
        let mut axis = Shape::new(1, ShapeKind::TimeAxis, 0.0, 100.0, 800.0, 30.0);
        axis.timeline = Some(Timeline { start: 2020.0, end: 2030.0, step: 1.0, style: AXIS_LINE, vertical: false });
        d.shapes.push(axis.clone());
        d.shapes.push(Shape::new(2, ShapeKind::TimeEvent, 100.0, 20.0, 100.0, 30.0));
        let mut flag = Shape::new(3, ShapeKind::TimeEvent, 400.0, 200.0, 100.0, 30.0);
        flag.timeline = Some(Timeline { start: 0.0, end: 0.0, step: 0.0, style: MARK_FLAG, vertical: false });
        d.shapes.push(flag);
        let turn = |d: &mut Diagram| {
            let mut a = d.shapes[0].clone();
            let mut t = a.timeline();
            t.vertical = !t.vertical;
            a.timeline = Some(t);
            std::mem::swap(&mut a.w, &mut a.h);
            turn_time_axis(d, a, |e| e.w);
        };
        turn(&mut d);
        // above -> left of the axis, at the same place along it and as far away
        assert_eq!((d.shapes[1].x, d.shapes[1].y), (-150.0, 235.0));
        assert_eq!(timeline_stem(&d, &d.shapes[1]), Some(((15.0, 250.0), (-50.0, 250.0), true)));
        // a flag below -> right of it, its line along its bottom to its left edge (the pole)
        assert_eq!((d.shapes[2].x, d.shapes[2].y), (100.0, 470.0));
        assert_eq!(timeline_stem(&d, &d.shapes[2]), Some(((15.0, 500.0), (100.0, 500.0), false)));
        turn(&mut d);
        assert_eq!((d.shapes[1].x, d.shapes[1].y), (100.0, 20.0));
        assert_eq!((d.shapes[2].x, d.shapes[2].y), (400.0, 200.0));
    }

    #[test]
    fn stretching_an_axis_carries_its_events() {
        let mut d = diagram(DiagramKind::Timeline, vec![]);
        let mut axis = Shape::new(1, ShapeKind::TimeAxis, 0.0, 100.0, 800.0, 30.0);
        axis.timeline = Some(Timeline { start: 2020.0, end: 2030.0, step: 1.0, style: AXIS_LINE, vertical: false });
        d.shapes.push(axis.clone());
        d.shapes.push(Shape::new(2, ShapeKind::TimeEvent, 100.0, 20.0, 100.0, 30.0));
        // twice as long from its left end: the event's middle goes from 150 to 300
        stretch_time_axis(&mut d, Shape { w: 1600.0, ..axis.clone() });
        assert_eq!((d.shapes[1].x, d.shapes[1].y), (250.0, 20.0));
        assert_eq!(d.shapes[0].w, 1600.0);
        // moved without a change of length: the event stays
        stretch_time_axis(&mut d, Shape { x: 50.0, w: 1600.0, ..axis.clone() });
        assert_eq!(d.shapes[1].x, 250.0);
    }

    #[test]
    fn axis_ticks_are_typed_or_counted() {
        let mut axis = Shape::new(1, ShapeKind::TimeAxis, 0.0, 0.0, 800.0, 30.0);
        axis.timeline = Some(Timeline { start: 2020.0, end: 2023.0, step: 1.0, style: AXIS_LINE, vertical: false });
        assert_eq!(axis.axis_ticks(), ["2020", "2021", "2022", "2023"]);
        axis.attributes = vec!["2021년 1월".into(), "".into(), "2022년 1월".into()];
        assert_eq!(axis.axis_ticks(), ["2021년 1월", "", "2022년 1월"]);
    }

    #[test]
    fn one_marker_per_group_but_symbols_stack() {
        let mut m = vec![];
        set_marker(&mut m, "heart", true);
        set_marker(&mut m, "tag-red", true);
        set_marker(&mut m, "idea", true);
        set_marker(&mut m, "tag-blue", true);
        set_marker(&mut m, "task-3", true);
        set_marker(&mut m, "task-done", true);
        assert_eq!(m, ["tag-blue", "task-done", "idea", "heart"]);
        set_marker(&mut m, "idea", false);
        assert_eq!(m, ["tag-blue", "task-done", "heart"]);
        assert!(MARKERS.iter().all(|d| (d.group as usize) < MARKER_GROUPS.len()));
    }

    fn diagram(kind: DiagramKind, shapes: Vec<Shape>) -> Diagram {
        let mut p = Project::new("t");
        let did = p.add_diagram(kind, None);
        let mut d = p.diagram_mut(did).unwrap().clone();
        d.shapes = shapes;
        d
    }

    #[test]
    fn port_owner_is_the_smallest_shape_near_the_port() {
        let d = diagram(DiagramKind::Component, vec![
            Shape::new(1, ShapeKind::Component, 0.0, 0.0, 200.0, 200.0),
            Shape::new(2, ShapeKind::Class, 50.0, 50.0, 60.0, 60.0),
            Shape::new(3, ShapeKind::Port, 45.0, 45.0, 10.0, 10.0),
            Shape::new(4, ShapeKind::Port, 500.0, 500.0, 10.0, 10.0),
        ]);
        assert_eq!(port_owner(&d, &d.shapes[2]), Some(2));
        assert_eq!(port_owner(&d, &d.shapes[3]), None);
    }

    #[test]
    fn snap_port_moves_to_the_nearest_edge() {
        let owner = Shape::new(1, ShapeKind::Component, 0.0, 0.0, 100.0, 100.0);
        let mut port = Shape::new(2, ShapeKind::Port, 5.0, 40.0, 10.0, 10.0);
        snap_port(&mut port, &owner);
        assert_eq!((port.x, port.y), (-5.0, 40.0));
        let mut port = Shape::new(3, ShapeKind::Port, 40.0, 88.0, 10.0, 10.0);
        snap_port(&mut port, &owner);
        assert_eq!((port.x, port.y), (40.0, 95.0));
    }

    #[test]
    fn attached_ports_only_on_port_taking_shapes() {
        let d = diagram(DiagramKind::Component, vec![
            Shape::new(1, ShapeKind::Component, 0.0, 0.0, 100.0, 100.0),
            Shape::new(2, ShapeKind::Note, 0.0, 0.0, 100.0, 100.0),
            Shape::new(3, ShapeKind::Port, 95.0, 40.0, 10.0, 10.0),
            Shape::new(4, ShapeKind::Port, 300.0, 40.0, 10.0, 10.0),
        ]);
        assert_eq!(attached_ports(&d, &d.shapes[0]), vec![3]);
        assert!(attached_ports(&d, &d.shapes[1]).is_empty());
    }

    #[test]
    fn ball_and_socket_on_each_other_are_joined() {
        let d = diagram(DiagramKind::Component, vec![
            Shape::new(1, ShapeKind::ProvidedInterface, 0.0, 0.0, 20.0, 20.0),
            Shape::new(2, ShapeKind::RequiredInterface, 0.0, 0.0, 20.0, 20.0),
            Shape::new(3, ShapeKind::ProvidedInterface, 0.0, 0.0, 20.0, 20.0),
            Shape::new(4, ShapeKind::RequiredInterface, 50.0, 0.0, 20.0, 20.0),
        ]);
        assert_eq!(joined_interfaces(&d, &d.shapes[0]), vec![2]);
        assert_eq!(joined_interfaces(&d, &d.shapes[1]), vec![1, 3]);
        assert!(joined_interfaces(&d, &d.shapes[3]).is_empty());
        assert!(opposite_interface(ShapeKind::ProvidedInterface, ShapeKind::RequiredInterface));
        assert!(!opposite_interface(ShapeKind::ProvidedInterface, ShapeKind::ProvidedInterface));
        assert!(!opposite_interface(ShapeKind::Class, ShapeKind::RequiredInterface));
    }

    #[test]
    fn press_lane_runs_straight_across_away_from_the_middle() {
        let a = Shape::new(1, ShapeKind::Class, 0.0, 0.0, 100.0, 60.0);
        let b = Shape::new(2, ShapeKind::Class, 200.0, 0.0, 100.0, 60.0);
        assert_eq!(press_lane(&a, &b, (50.0, 30.0)), None);
        let (fa, fb) = press_lane(&a, &b, (50.0, 12.0)).unwrap();
        assert_eq!(fa, (1.0, 0.2));
        assert_eq!(fb, (0.0, 0.2));
        let (fa, fb) = press_lane(&b, &a, (250.0, 12.0)).unwrap();
        assert_eq!((fa.0, fb.0), (0.0, 1.0));
        let u = Shape::new(3, ShapeKind::UseCase, 200.0, 0.0, 100.0, 60.0);
        assert_eq!(press_lane(&a, &u, (50.0, 12.0)), None);
    }

    #[test]
    fn set_divider_keeps_lines_apart() {
        let mut s = Shape::new(1, ShapeKind::AltFragment, 0.0, 100.0, 300.0, 200.0);
        s.dividers = Some(vec![Divider { y: 80.0, guard: String::new() }, Divider { y: 140.0, guard: String::new() }]);
        set_divider(&mut s, 0, 110.0);
        assert_eq!(s.alt_dividers()[0].y, ALT_HEAD);
        set_divider(&mut s, 0, 300.0);
        assert_eq!(s.alt_dividers()[0].y, 120.0);
        set_divider(&mut s, 1, 1000.0);
        assert_eq!(s.alt_dividers()[1].y, 190.0);
        set_divider(&mut s, 5, 150.0);
        assert_eq!(s.alt_dividers().len(), 2);
    }

    #[test]
    fn shift_lane_contents_moves_only_what_is_beyond() {
        let lane = Shape::new(1, ShapeKind::VerticalSwimlane, 0.0, 0.0, 300.0, 200.0);
        let mut d = diagram(DiagramKind::Activity, vec![
            lane.clone(),
            Shape::new(2, ShapeKind::Action, 30.0, 30.0, 40.0, 40.0),
            Shape::new(3, ShapeKind::Action, 230.0, 30.0, 40.0, 40.0),
            Shape::new(4, ShapeKind::Action, 530.0, 30.0, 40.0, 40.0),
        ]);
        shift_lane_contents(&mut d, &lane, 150.0, 40.0);
        let xs: Vec<f32> = d.shapes.iter().map(|s| s.x).collect();
        assert_eq!(xs, vec![0.0, 30.0, 270.0, 530.0]);
    }
}
