//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.graphics.j2me.workarea
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::javax::swing::*;
// use crate::javax::swing::tree::DefaultMutableTreeNode::DefaultMutableTreeNode;
// use crate::javax::swing::tree::MutableTreeNode::MutableTreeNode;
// use crate::javax::swing::tree::TreePath::TreePath;
use crate::org::allbinary::graphics::j2me::workarea::canvas::CanvasTreeLabel::CanvasTreeLabel;
use crate::org::allbinary::graphics::j2me::workarea::canvas::event::MyCanvasEvent::MyCanvasEvent;
use crate::org::allbinary::graphics::j2me::workarea::canvas::event::MyCanvasEventService::MyCanvasEventService;
use crate::org::allbinary::graphics::j2me::workarea::canvas::event::MyCanvasEventSource::MyCanvasEventSource;
use crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEvent::MyGraphicItemEvent;
use crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEventService::MyGraphicItemEventService;
use crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEventSource::MyGraphicItemEventSource;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
// use crate::java::awt::GridLayout::GridLayout;
// use crate::java::awt::event::MouseAdapter::MouseAdapter;
// use crate::java::awt::event::MouseEvent::MouseEvent;
// use crate::javax::swing::JMenuItem::JMenuItem;
// use crate::javax::swing::JPanel::JPanel;
// use crate::javax::swing::JPopupMenu::JPopupMenu;
// use crate::javax::swing::JScrollPane::JScrollPane;
// use crate::javax::swing::event::PopupMenuEvent::PopupMenuEvent;
// use crate::javax::swing::event::PopupMenuListener::PopupMenuListener;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct WorkAreaJTreeJPanel {
    pub base: JPanel,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub rootTreeNode: Option<Rc<RefCell<DefaultMutableTreeNode>>>,
    pub workAreaJTree: Option<Rc<RefCell<JTree>>>,
    pub highlightedBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub copyJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub deleteJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub itemJPopupMenu: Option<Rc<RefCell<JPopupMenu>>>,
    pub itemJScrollPane1: Option<Rc<RefCell<JScrollPane>>>,
    pub rotateJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub workAreaPropertiesJPanel: Option<Rc<RefCell<JPanel>>>,
}


impl WorkAreaJTreeJPanel {
    

    pub fn new_struct(mut workAreaName: String) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            logUtil: None,
            commonStrings: None,
            rootTreeNode: None,
            workAreaJTree: None,
            highlightedBasicArrayList: None,
            copyJMenuItem: None,
            deleteJMenuItem: None,
            itemJPopupMenu: None,
            itemJScrollPane1: None,
            rotateJMenuItem: None,
            workAreaPropertiesJPanel: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.initComponents();
        this.rootTreeNode = DefaultMutableTreeNode::new(workAreaName.clone());
        jcall!(this.workAreaPropertiesJPanel).removeAll();
        this.updateTree();
        this.highlightedBasicArrayList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this
    }

    pub fn new(mut workAreaName: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(workAreaName))))
    }
    

    pub fn add(&mut self, mut treeNode: Option<Rc<RefCell<MutableTreeNode>>>) {
        jcall!(self.rootTreeNode).add(treeNode.clone());
    }
    

    pub fn updateTree(&mut self) {
        self.workAreaJTree = JTree::new(self.rootTreeNode.clone());
        jcall!(self.workAreaJTree).addMouseListener(WorkAreaJTreeJPanelAnonymous6::new(self as *const Self as *mut Self, None));
        jcall!(self.workAreaPropertiesJPanel).removeAll();
        jcall!(self.workAreaPropertiesJPanel).add(self.workAreaJTree.clone());
    }
    

    pub fn getNode(&mut self, mut treePathArray: Vec<Option<Rc<RefCell<TreePath>>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut basicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        if !treePathArray.is_empty() {
            for index in (0..(treePathArray.len() as i32)) {
                jcall!(basicArrayList).add(crate::java_into_object(self.getNode_TreePath(treePathArray[(index) as usize].clone())));
            }
        }
        return basicArrayList.clone();
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn getNode_TreePath(&mut self, mut treePath: Option<Rc<RefCell<TreePath>>>) -> Option<Rc<RefCell<DefaultMutableTreeNode>>> {
        if treePath.is_some() {
            let mut obj: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(treePath).getPath();
            if !obj.is_empty() {
                let mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>> = (obj[((obj.len() as i32) - 1) as usize]).clone() /* as DefaultMutableTreeNode */;
                return node.clone();
            }
        }
        return None;
    }
    

    // throws Exception
    pub fn deselectAll(&mut self) {
        let mut size: i32 = jcall!(self.highlightedBasicArrayList).size();
        jcall!(self.logUtil).putF(format!("{}{}", String::from("size: "), size), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("deselectAll"));
        for index in (0..size) {
            let mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>> = (jcall!(self.highlightedBasicArrayList).get(index.clone())).clone() /* as DefaultMutableTreeNode */;
            MyGraphicItemEventService::fire(MyGraphicItemEvent::new(crate::java_into_object(crate::java_into_object((MyGraphicItemEventSource::new2(unsafe { crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEventService::MyGraphicItemEventService_DESELECT.clone() }.clone(), node.clone())).clone()))));
        }
        jcall!(self.highlightedBasicArrayList).clear();
    }
    

    // throws Exception
    pub fn selectGraphicItem(&mut self, mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>>) {
        jcall!(self.highlightedBasicArrayList).add(crate::java_into_object(node.clone()));
        MyGraphicItemEventService::fire(MyGraphicItemEvent::new(crate::java_into_object(crate::java_into_object((MyGraphicItemEventSource::new2(unsafe { crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEventService::MyGraphicItemEventService_SELECT.clone() }.clone(), node.clone())).clone()))));
    }
    

    // throws Exception
    pub fn removeGraphicItem(&mut self, mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>>) {
        MyGraphicItemEventService::fire(MyGraphicItemEvent::new(crate::java_into_object(crate::java_into_object((MyGraphicItemEventSource::new2(unsafe { crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEventService::MyGraphicItemEventService_DELETE.clone() }.clone(), node.clone())).clone()))));
    }
    

    // throws Exception
    pub fn removeCanvas(&mut self, mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>>) {
        MyCanvasEventService::fire(MyCanvasEvent::new(crate::java_into_object(crate::java_into_object((MyCanvasEventSource::new2(unsafe { crate::org::allbinary::graphics::j2me::workarea::canvas::event::MyCanvasEventService::MyCanvasEventService_DELETE.clone() }.clone(), node.clone())).clone()))));
    }
    

    // throws Exception
    pub fn remove(&mut self, mut treePath: Option<Rc<RefCell<TreePath>>>) {
        let mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>> = self.getNode_TreePath(treePath.clone());
        if node.is_some() {
            if (jcall!(node).getUserObject()).is_some() /* instanceof CanvasTreeLabel */ {
                self.removeCanvas(node.clone());
            } else {
                self.removeGraphicItem(node.clone());
            }
        }
        let mut parent: Option<Rc<RefCell<DefaultMutableTreeNode>>> = (jcall!(node).getParent()).clone() /* as DefaultMutableTreeNode */;
        jcall!(parent).remove(node.clone());
    }
    

    // throws Exception
    pub fn copy(&mut self) {
        let mut treePath: Option<Rc<RefCell<TreePath>>> = jcall!(self.workAreaJTree).getSelectionPath();
        self.copy1(treePath.clone());
        self.updateTree();
        self.expand();
        self.repaint();
    }
    

    // throws Exception
    // Java overloaded method: Rust needs a different name
    pub fn copy1(&mut self, mut treePath: Option<Rc<RefCell<TreePath>>>) {
        let mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>> = self.getNode_TreePath(treePath.clone());
        if node.is_some() {
            if (jcall!(node).getUserObject()).is_some() /* instanceof CanvasTreeLabel */ {
                MyCanvasEventService::fire(MyCanvasEvent::new(crate::java_into_object(crate::java_into_object((MyCanvasEventSource::new2(unsafe { crate::org::allbinary::graphics::j2me::workarea::canvas::event::MyCanvasEventService::MyCanvasEventService_DUPLICATE.clone() }.clone(), node.clone())).clone()))));
            } else {
                MyGraphicItemEventService::fire(MyGraphicItemEvent::new(crate::java_into_object(crate::java_into_object((MyGraphicItemEventSource::new2(unsafe { crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEventService::MyGraphicItemEventService_DUPLICATE.clone() }.clone(), node.clone())).clone()))));
            }
        }
    }
    

    // throws Exception
    pub fn rotate(&mut self, mut treePath: Option<Rc<RefCell<TreePath>>>, mut angle: f64) {
        let mut node: Option<Rc<RefCell<DefaultMutableTreeNode>>> = self.getNode_TreePath(treePath.clone());
        if node.is_some() {
            if (jcall!(node).getUserObject()).is_some() /* instanceof CanvasTreeLabel */ {
                MyCanvasEventService::fire(MyCanvasEvent::new(crate::java_into_object(crate::java_into_object((MyCanvasEventSource::new3(unsafe { crate::org::allbinary::graphics::j2me::workarea::canvas::event::MyCanvasEventService::MyCanvasEventService_ROTATE.clone() }.clone(), angle.clone(), node.clone())).clone()))));
            } else {
                MyGraphicItemEventService::fire(MyGraphicItemEvent::new(crate::java_into_object(crate::java_into_object((MyGraphicItemEventSource::new3(unsafe { crate::org::allbinary::graphics::j2me::workarea::tools::event::MyGraphicItemEventService::MyGraphicItemEventService_ROTATE.clone() }.clone(), angle.clone(), node.clone())).clone()))));
            }
        }
    }
    

    pub fn getRootTreeNode(&mut self) -> Option<Rc<RefCell<MutableTreeNode>>> {
        return self.rootTreeNode.clone();
    }
    

    pub fn expand(&mut self) {
        jcall!(self.workAreaJTree).expandRow(0);
        jcall!(self.workAreaJTree).expandRow(1);
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn expand1(&mut self, mut treePath: Option<Rc<RefCell<TreePath>>>) {
        jcall!(self.workAreaJTree).expandPath(treePath.clone());
    }
    

    pub fn initComponents(&mut self) {
        self.itemJPopupMenu = JPopupMenu::new();
        self.deleteJMenuItem = JMenuItem::new();
        self.copyJMenuItem = JMenuItem::new();
        self.rotateJMenuItem = JMenuItem::new();
        self.itemJScrollPane1 = JScrollPane::new();
        self.workAreaPropertiesJPanel = JPanel::new();
        jcall!(self.itemJPopupMenu).addPopupMenuListener(WorkAreaJTreeJPanelAnonymous5::new(self as *const Self as *mut Self, None));
        jcall!(self.deleteJMenuItem).setText(String::from("Delete"));
        jcall!(self.deleteJMenuItem).addMouseListener(WorkAreaJTreeJPanelAnonymous4::new(self as *const Self as *mut Self, None));
        jcall!(self.itemJPopupMenu).add(self.deleteJMenuItem.clone());
        jcall!(self.copyJMenuItem).setText(String::from("Copy"));
        jcall!(self.copyJMenuItem).addMouseListener(WorkAreaJTreeJPanelAnonymous3::new(self as *const Self as *mut Self, None));
        jcall!(self.itemJPopupMenu).add(self.copyJMenuItem.clone());
        jcall!(self.rotateJMenuItem).setText(String::from("Rotate 45*"));
        jcall!(self.rotateJMenuItem).addMouseListener(WorkAreaJTreeJPanelAnonymous2::new(self as *const Self as *mut Self, None));
        jcall!(self.itemJPopupMenu).add(self.rotateJMenuItem.clone());
        self.setLayout(GridLayout::new(1, 1));
        jcall!(self.workAreaPropertiesJPanel).addMouseListener(WorkAreaJTreeJPanelAnonymous1::new(self as *const Self as *mut Self, None));
        jcall!(self.workAreaPropertiesJPanel).setLayout(GridLayout::new(1, 0));
        jcall!(self.itemJScrollPane1).setViewportView(self.workAreaPropertiesJPanel.clone());
        { let java_arguments = (self.itemJScrollPane1.clone(),); self.add(java_arguments.0) };
    }
    

    pub fn rotateJMenuItemMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut treePath: Option<Rc<RefCell<TreePath>>> = jcall!(self.workAreaJTree).getSelectionPath();
            self.rotate(treePath.clone(), 45.0);
            self.updateTree();
            self.expand();
            self.repaint();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("rotateJMenuItemMousePressed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn workAreaJTreeMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut selectedTreePathArray: Vec<Option<Rc<RefCell<TreePath>>>> = jcall!(self.workAreaJTree).getSelectionPaths();
            let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.getNode(selectedTreePathArray.clone());
            if jcall!(list).size() > 0 {
                if match (&(jcall!(evt).getModifiers() & ({ let java_field = jcall!(evt).BUTTON3_MASK.clone(); java_field })), &({ let java_field = jcall!(evt).BUTTON3_MASK.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    for index in (0..(selectedTreePathArray.len() as i32)) {
                        let mut defaultMutableTreeNode: Option<Rc<RefCell<DefaultMutableTreeNode>>> = (jcall!(list).get(index.clone())).clone() /* as DefaultMutableTreeNode */;
                        if (jcall!(defaultMutableTreeNode).getUserObject()).is_some() /* instanceof CanvasTreeLabel */ {
                            { let java_receiver = self.itemJPopupMenu.clone(); let java_arguments = (None /* Java this: a &mut self method has no Rc of itself */, jcall!(evt).getX(), jcall!(evt).getY(),); jcall!(java_receiver).show(java_arguments.0, java_arguments.1, java_arguments.2); };
                        } else {
                            { let java_receiver = self.itemJPopupMenu.clone(); let java_arguments = (None /* Java this: a &mut self method has no Rc of itself */, jcall!(evt).getX(), jcall!(evt).getY(),); jcall!(java_receiver).show(java_arguments.0, java_arguments.1, java_arguments.2); };
                        }
                    }
                }
                if match (&(jcall!(evt).getModifiers() & ({ let java_field = jcall!(evt).BUTTON1_MASK.clone(); java_field })), &({ let java_field = jcall!(evt).BUTTON1_MASK.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    self.deselectAll();
                    for index in (0..(selectedTreePathArray.len() as i32)) {
                        let mut defaultMutableTreeNode: Option<Rc<RefCell<DefaultMutableTreeNode>>> = (jcall!(list).get(index.clone())).clone() /* as DefaultMutableTreeNode */;
                        if (jcall!(defaultMutableTreeNode).getUserObject()).is_some() /* instanceof CanvasTreeLabel */ {
                            MyCanvasEventService::fire(MyCanvasEvent::new(crate::java_into_object(crate::java_into_object((MyCanvasEventSource::new2(unsafe { crate::org::allbinary::graphics::j2me::workarea::canvas::event::MyCanvasEventService::MyCanvasEventService_SELECT.clone() }.clone(), defaultMutableTreeNode.clone())).clone()))));
                        } else {
                            self.selectGraphicItem(defaultMutableTreeNode.clone());
                        }
                    }
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("workAreaJTreeMousePressed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn itemJPopupMenuPopupMenuWillBecomeInvisible(&mut self, mut evt: Option<Rc<RefCell<PopupMenuEvent>>>) {
    }
    

    pub fn itemJPopupMenuPopupMenuWillBecomeVisible(&mut self, mut evt: Option<Rc<RefCell<PopupMenuEvent>>>) {
    }
    

    pub fn copyJMenuItemMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.copy();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("copyJMenuItemMousePressed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn deleteJMenuItemMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut selectedTreePathArray: Vec<Option<Rc<RefCell<TreePath>>>> = jcall!(self.workAreaJTree).getSelectionPaths();
            for index in (0..(selectedTreePathArray.len() as i32)) {
                let mut treePath: Option<Rc<RefCell<TreePath>>> = selectedTreePathArray[(index) as usize].clone();
                self.remove(treePath.clone());
                self.updateTree();
                self.expand();
                self.repaint();
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("deleteJMenuItemMousePressed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn workAreaPropertiesJPanelMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
    }
}
impl std::ops::Deref for WorkAreaJTreeJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for WorkAreaJTreeJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct WorkAreaJTreeJPanelAnonymous1 {
    pub base: MouseAdapter,
    pub jouter: *mut WorkAreaJTreeJPanel,
    pub jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>,
}


impl WorkAreaJTreeJPanelAnonymous1 {

    pub fn new_struct(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).workAreaPropertiesJPanelMousePressed(evt.clone());
        }
}
impl std::ops::Deref for WorkAreaJTreeJPanelAnonymous1 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for WorkAreaJTreeJPanelAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct WorkAreaJTreeJPanelAnonymous2 {
    pub base: MouseAdapter,
    pub jouter: *mut WorkAreaJTreeJPanel,
    pub jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>,
}


impl WorkAreaJTreeJPanelAnonymous2 {

    pub fn new_struct(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).rotateJMenuItemMousePressed(evt.clone());
        }
}
impl std::ops::Deref for WorkAreaJTreeJPanelAnonymous2 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for WorkAreaJTreeJPanelAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct WorkAreaJTreeJPanelAnonymous3 {
    pub base: MouseAdapter,
    pub jouter: *mut WorkAreaJTreeJPanel,
    pub jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>,
}


impl WorkAreaJTreeJPanelAnonymous3 {

    pub fn new_struct(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).copyJMenuItemMousePressed(evt.clone());
        }
}
impl std::ops::Deref for WorkAreaJTreeJPanelAnonymous3 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for WorkAreaJTreeJPanelAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct WorkAreaJTreeJPanelAnonymous4 {
    pub base: MouseAdapter,
    pub jouter: *mut WorkAreaJTreeJPanel,
    pub jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>,
}


impl WorkAreaJTreeJPanelAnonymous4 {

    pub fn new_struct(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).deleteJMenuItemMousePressed(evt.clone());
        }
}
impl std::ops::Deref for WorkAreaJTreeJPanelAnonymous4 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for WorkAreaJTreeJPanelAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct WorkAreaJTreeJPanelAnonymous5 {
    pub base: PopupMenuListener,
    pub jouter: *mut WorkAreaJTreeJPanel,
    pub jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>,
}


impl WorkAreaJTreeJPanelAnonymous5 {

    pub fn new_struct(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Self {
        let mut this = Self {
            base: PopupMenuListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn popupMenuCanceled(&mut self, mut evt: Option<Rc<RefCell<PopupMenuEvent>>>) {
        }
        

        pub fn popupMenuWillBecomeInvisible(&mut self, mut evt: Option<Rc<RefCell<PopupMenuEvent>>>) {
            (unsafe { &mut *self.jouter }).itemJPopupMenuPopupMenuWillBecomeInvisible(evt.clone());
        }
        

        pub fn popupMenuWillBecomeVisible(&mut self, mut evt: Option<Rc<RefCell<PopupMenuEvent>>>) {
            (unsafe { &mut *self.jouter }).itemJPopupMenuPopupMenuWillBecomeVisible(evt.clone());
        }
}
impl std::ops::Deref for WorkAreaJTreeJPanelAnonymous5 {
    type Target = PopupMenuListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for WorkAreaJTreeJPanelAnonymous5 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct WorkAreaJTreeJPanelAnonymous6 {
    pub base: MouseAdapter,
    pub jouter: *mut WorkAreaJTreeJPanel,
    pub jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>,
}


impl WorkAreaJTreeJPanelAnonymous6 {

    pub fn new_struct(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut WorkAreaJTreeJPanel, jouter_rc: Option<Rc<RefCell<WorkAreaJTreeJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).workAreaJTreeMousePressed(evt.clone());
        }
}
impl std::ops::Deref for WorkAreaJTreeJPanelAnonymous6 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for WorkAreaJTreeJPanelAnonymous6 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



