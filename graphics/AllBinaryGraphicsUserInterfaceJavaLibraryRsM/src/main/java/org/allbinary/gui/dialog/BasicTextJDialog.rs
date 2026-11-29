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
// package org.allbinary.gui.dialog
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::thread::ARunnable::ARunnable;
// use crate::java::awt::EventQueue::EventQueue;
// use crate::java::awt::Frame::Frame;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::GroupLayout::GroupLayout;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JDialog::JDialog;
// use crate::javax::swing::JFrame::JFrame;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::WindowConstants::WindowConstants;
use super::CloseJDialogListenerInterface::CloseJDialogListenerInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasicTextJDialog {
    pub base: JDialog,
    pub closeListenerInterface: Option<Rc<RefCell<dyn CloseJDialogListenerInterface>>>,
    pub jButton1: Option<Rc<RefCell<JButton>>>,
    pub textJLabel: Option<Rc<RefCell<JLabel>>>,
}


impl BasicTextJDialog {
    

    pub fn new_struct3(mut parent: Option<Rc<RefCell<Frame>>>, mut modal: bool, mut text: String) -> Self {
        let mut this = Self {
            base: JDialog::new_struct2(parent.clone(), modal.clone()),
            closeListenerInterface: None,
            jButton1: None,
            textJLabel: None,
        };
        // super(...) is in the struct literal above
        this.initComponents();
        this.setText(text.clone());
        this
    }

    pub fn new3(mut parent: Option<Rc<RefCell<Frame>>>, mut modal: bool, mut text: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct3(parent, modal, text))))
    }
    

    pub fn setText(&mut self, mut text: String) {
        jcall!(self.textJLabel).setText(text.clone());
    }
    

    pub fn addCloseListener(&mut self, mut closeListenerInterface: Option<Rc<RefCell<dyn CloseJDialogListenerInterface>>>) {
        self.closeListenerInterface = closeListenerInterface.clone();
    }
    

    pub fn new_struct1(mut text: String) -> Self {
        let mut this = Self {
            base: JDialog::new_struct(),
            closeListenerInterface: None,
            jButton1: None,
            textJLabel: None,
        };
        this.initComponents();
        jcall!(this.textJLabel).setText(text.clone());
        this
    }

    pub fn new1(mut text: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct1(text))))
    }
    

    pub fn initComponents(&mut self) {
        self.jButton1 = JButton::new();
        self.textJLabel = JLabel::new();
        { let java_arguments = (unsafe { crate::javax::swing::WindowConstants::WindowConstants_DISPOSE_ON_CLOSE.clone() }.clone(),); self.setDefaultCloseOperation(java_arguments.0) };
        jcall!(self.jButton1).setText(String::from("OK"));
        jcall!(self.jButton1).addActionListener(BasicTextJDialogAnonymous2::new(self as *const Self as *mut Self, None));
        jcall!(self.textJLabel).setText(String::from("No Text Set"));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.getContentPane());
        jcall!(self.getContentPane()).setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addGroup(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addGap(80, 80, 80)).addComponent(self.jButton1.clone()))).addGroup(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addContainerGap()).addComponent(self.textJLabel.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 184, i16::MAX.clone())))).addContainerGap()));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addGap(20, 20, 20)).addComponent(self.textJLabel.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), 20, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addGap(30, 30, 30)).addComponent(self.jButton1.clone())));
        self.pack();
    }
    

    pub fn jButton1ActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.setVisible(false);
        if self.closeListenerInterface.is_some() {
            jcall!(self.closeListenerInterface).onClose();
        }
    }
    

    pub fn main(mut args: Vec<String>) {
        EventQueue::invokeLater(BasicTextJDialogAnonymous1::new());
    }
}
impl std::ops::Deref for BasicTextJDialog {
    type Target = JDialog;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicTextJDialog {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct BasicTextJDialogAnonymous1 {
    pub base: ARunnable,
}


impl BasicTextJDialogAnonymous1 {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: ARunnable::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
        

        pub fn run(&mut self) {
            jcall!(BasicTextJDialog::new3(JFrame::new(), true, String::from("Test"))).setVisible(true);
        }
}
impl std::ops::Deref for BasicTextJDialogAnonymous1 {
    type Target = ARunnable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicTextJDialogAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::thread::ARunnable::ARunnableDyn for BasicTextJDialogAnonymous1 {
    fn as_ARunnable(&self) -> &crate::org::allbinary::thread::ARunnable::ARunnable { &self.base }
    fn as_ARunnable_mut(&mut self) -> &mut crate::org::allbinary::thread::ARunnable::ARunnable { &mut self.base }
}
impl crate::Runnable for BasicTextJDialogAnonymous1 {
    fn run(&mut self) { Self::run(self) }
}


pub struct BasicTextJDialogAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut BasicTextJDialog,
    pub jouter_rc: Option<Rc<RefCell<BasicTextJDialog>>>,
}


impl BasicTextJDialogAnonymous2 {

    pub fn new_struct(jouter: *mut BasicTextJDialog, jouter_rc: Option<Rc<RefCell<BasicTextJDialog>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut BasicTextJDialog, jouter_rc: Option<Rc<RefCell<BasicTextJDialog>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).jButton1ActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for BasicTextJDialogAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicTextJDialogAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



