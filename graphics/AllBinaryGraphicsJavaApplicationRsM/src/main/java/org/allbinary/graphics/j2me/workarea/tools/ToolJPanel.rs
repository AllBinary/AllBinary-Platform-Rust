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
// package org.allbinary.graphics.j2me.workarea.tools
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::Font::Font;
// use crate::java::awt::GridLayout::GridLayout;
// use crate::java::awt::event::MouseAdapter::MouseAdapter;
// use crate::java::awt::event::MouseEvent::MouseEvent;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JList::JList;
// use crate::javax::swing::JPanel::JPanel;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ToolJPanel {
    pub base: JPanel,
    pub arcJButton: Option<Rc<RefCell<JButton>>>,
    pub charJButton: Option<Rc<RefCell<JButton>>>,
    pub colorJList: Option<Rc<RefCell<JList>>>,
    pub colorJPanel: Option<Rc<RefCell<JPanel>>>,
    pub dottedArcJButton: Option<Rc<RefCell<JButton>>>,
    pub dottedFillArcJButton: Option<Rc<RefCell<JButton>>>,
    pub dottedFillRectJButton: Option<Rc<RefCell<JButton>>>,
    pub dottedFillRountRectJButton: Option<Rc<RefCell<JButton>>>,
    pub dottedLineJButton: Option<Rc<RefCell<JButton>>>,
    pub dottedRectButton: Option<Rc<RefCell<JButton>>>,
    pub fillArcJButton: Option<Rc<RefCell<JButton>>>,
    pub fillRectJButton: Option<Rc<RefCell<JButton>>>,
    pub fillRoundRectJButton: Option<Rc<RefCell<JButton>>>,
    pub imageJButton: Option<Rc<RefCell<JButton>>>,
    pub lineJButton: Option<Rc<RefCell<JButton>>>,
    pub rectJButton: Option<Rc<RefCell<JButton>>>,
    pub roundRectJButton: Option<Rc<RefCell<JButton>>>,
    pub stringJButton: Option<Rc<RefCell<JButton>>>,
}


impl ToolJPanel {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            arcJButton: None,
            charJButton: None,
            colorJList: None,
            colorJPanel: None,
            dottedArcJButton: None,
            dottedFillArcJButton: None,
            dottedFillRectJButton: None,
            dottedFillRountRectJButton: None,
            dottedLineJButton: None,
            dottedRectButton: None,
            fillArcJButton: None,
            fillRectJButton: None,
            fillRoundRectJButton: None,
            imageJButton: None,
            lineJButton: None,
            rectJButton: None,
            roundRectJButton: None,
            stringJButton: None,
        };
        this.initComponents();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn initComponents(&mut self) {
        self.lineJButton = JButton::new();
        self.rectJButton = JButton::new();
        self.arcJButton = JButton::new();
        self.stringJButton = JButton::new();
        self.charJButton = JButton::new();
        self.roundRectJButton = JButton::new();
        self.imageJButton = JButton::new();
        self.fillArcJButton = JButton::new();
        self.fillRectJButton = JButton::new();
        self.fillRoundRectJButton = JButton::new();
        self.dottedLineJButton = JButton::new();
        self.dottedRectButton = JButton::new();
        self.dottedArcJButton = JButton::new();
        self.dottedFillRectJButton = JButton::new();
        self.dottedFillArcJButton = JButton::new();
        self.dottedFillRountRectJButton = JButton::new();
        self.colorJPanel = JPanel::new();
        self.colorJList = JList::new();
        self.setLayout(GridLayout::new(17, 1));
        jcall!(self.lineJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.lineJButton).setText(LinesGraphicItem::LinesGraphicItem::getStaticName());
        jcall!(self.lineJButton).addMouseListener(ToolJPanelAnonymous16::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.lineJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.rectJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.rectJButton).setText(String::from("Rect"));
        jcall!(self.rectJButton).addMouseListener(ToolJPanelAnonymous15::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.rectJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.arcJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.arcJButton).setText(String::from("Arc"));
        jcall!(self.arcJButton).addMouseListener(ToolJPanelAnonymous14::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.arcJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.stringJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.stringJButton).setText(String::from("String"));
        jcall!(self.stringJButton).addMouseListener(ToolJPanelAnonymous13::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.stringJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.charJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.charJButton).setText(String::from("Char"));
        jcall!(self.charJButton).addMouseListener(ToolJPanelAnonymous12::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.charJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.roundRectJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.roundRectJButton).setText(String::from("Round Rect"));
        jcall!(self.roundRectJButton).addMouseListener(ToolJPanelAnonymous11::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.roundRectJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.imageJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.imageJButton).setText(String::from("Image"));
        jcall!(self.imageJButton).addMouseListener(ToolJPanelAnonymous10::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.imageJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.fillArcJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.fillArcJButton).setText(String::from("Fill Arc"));
        jcall!(self.fillArcJButton).addMouseListener(ToolJPanelAnonymous9::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.fillArcJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.fillRectJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.fillRectJButton).setText(String::from("Fill Rect"));
        jcall!(self.fillRectJButton).addMouseListener(ToolJPanelAnonymous8::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.fillRectJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.fillRoundRectJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.fillRoundRectJButton).setText(String::from("Fill Rnd Rect"));
        jcall!(self.fillRoundRectJButton).addMouseListener(ToolJPanelAnonymous7::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.fillRoundRectJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.dottedLineJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.dottedLineJButton).setText(String::from("Dot Line"));
        jcall!(self.dottedLineJButton).addMouseListener(ToolJPanelAnonymous6::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.dottedLineJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.dottedRectButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.dottedRectButton).setText(String::from("Dot Rect"));
        jcall!(self.dottedRectButton).addMouseListener(ToolJPanelAnonymous5::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.dottedRectButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.dottedArcJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.dottedArcJButton).setText(String::from("Dot Arc"));
        jcall!(self.dottedArcJButton).addMouseListener(ToolJPanelAnonymous4::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.dottedArcJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.dottedFillRectJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.dottedFillRectJButton).setText(String::from("Dot Fill Rect"));
        jcall!(self.dottedFillRectJButton).addMouseListener(ToolJPanelAnonymous3::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.dottedFillRectJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.dottedFillArcJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.dottedFillArcJButton).setText(String::from("Dot Fill Arc"));
        jcall!(self.dottedFillArcJButton).addMouseListener(ToolJPanelAnonymous2::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.dottedFillArcJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.dottedFillRountRectJButton).setFont(Font::new(String::from("Dialog"), 0, 10).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>));
        jcall!(self.dottedFillRountRectJButton).setText(String::from("Dot Fill Rnd Rect"));
        jcall!(self.dottedFillRountRectJButton).addMouseListener(ToolJPanelAnonymous1::new(self as *const Self as *mut Self, None));
        { let java_arguments = (self.dottedFillRountRectJButton.clone(),); self.add(java_arguments.0) };
        jcall!(self.colorJPanel).setLayout(GridLayout::new(1, 1));
        jcall!(self.colorJPanel).add(self.colorJList.clone());
        { let java_arguments = (self.colorJPanel.clone(),); self.add(java_arguments.0) };
    }
    

    pub fn dottedFillRountRectJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.dottedFillRountRectJButton).getText());
    }
    

    pub fn dottedFillArcJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.dottedFillArcJButton).getText());
    }
    

    pub fn dottedFillRectJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.dottedFillRectJButton).getText());
    }
    

    pub fn dottedArcJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.dottedArcJButton).getText());
    }
    

    pub fn dottedRectButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.dottedRectButton).getText());
    }
    

    pub fn dottedLineJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.dottedLineJButton).getText());
    }
    

    pub fn fillRoundRectJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.fillRoundRectJButton).getText());
    }
    

    pub fn fillRectJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.fillRectJButton).getText());
    }
    

    pub fn fillArcJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.fillArcJButton).getText());
    }
    

    pub fn imageJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.imageJButton).getText());
    }
    

    pub fn roundRectJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.roundRectJButton).getText());
    }
    

    pub fn charJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.charJButton).getText());
    }
    

    pub fn stringJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.stringJButton).getText());
    }
    

    pub fn arcJButtonMousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.arcJButton).getText());
    }
    

    pub fn rectJButtonMouseClicked(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.rectJButton).getText());
    }
    

    pub fn lineJButtonMouseClicked(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
        jcall!(ToolFactory::ToolFactory::getInstance()).setSelectedTool(jcall!(self.lineJButton).getText());
    }
}
impl std::ops::Deref for ToolJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous1 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous1 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).dottedFillRountRectJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous1 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous2 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous2 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).dottedFillArcJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous2 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous3 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous3 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).dottedFillRectJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous3 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous4 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous4 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).dottedArcJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous4 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous5 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous5 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).dottedRectButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous5 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous5 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous6 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous6 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).dottedLineJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous6 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous6 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous7 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous7 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).fillRoundRectJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous7 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous7 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous8 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous8 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).fillRectJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous8 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous8 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous9 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous9 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).fillArcJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous9 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous9 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous10 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous10 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).imageJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous10 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous10 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous11 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous11 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).roundRectJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous11 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous11 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous12 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous12 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).charJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous12 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous12 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous13 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous13 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).stringJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous13 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous13 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous14 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous14 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mousePressed(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).arcJButtonMousePressed(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous14 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous14 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous15 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous15 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mouseClicked(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).rectJButtonMouseClicked(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous15 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous15 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ToolJPanelAnonymous16 {
    pub base: MouseAdapter,
    pub jouter: *mut ToolJPanel,
    pub jouter_rc: Option<Rc<RefCell<ToolJPanel>>>,
}


impl ToolJPanelAnonymous16 {

    pub fn new_struct(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Self {
        let mut this = Self {
            base: MouseAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ToolJPanel, jouter_rc: Option<Rc<RefCell<ToolJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn mouseClicked(&mut self, mut evt: Option<Rc<RefCell<MouseEvent>>>) {
            (unsafe { &mut *self.jouter }).lineJButtonMouseClicked(evt.clone());
        }
}
impl std::ops::Deref for ToolJPanelAnonymous16 {
    type Target = MouseAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ToolJPanelAnonymous16 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



