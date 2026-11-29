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
use crate::java::io::File::File;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
// use crate::java::awt::EventQueue::EventQueue;
// use crate::java::awt::Frame::Frame;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::JDialog::JDialog;
// use crate::javax::swing::JFileChooser::JFileChooser;
// use crate::javax::swing::JFrame::JFrame;
// use crate::javax::swing::WindowConstants::WindowConstants;
use super::FileJDialogListenerInterface::FileJDialogListenerInterface;
use super::GroupLayout::GroupLayout;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct FileJDialog {
    pub base: JDialog,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub finishedListenerInterface: Option<Rc<RefCell<dyn FileJDialogListenerInterface>>>,
    pub jFileChooser1: Option<Rc<RefCell<JFileChooser>>>,
}


impl FileJDialog {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: JDialog::new_struct(),
            logUtil: None,
            finishedListenerInterface: None,
            jFileChooser1: None,
        };
        this.logUtil = LogUtil::getInstance();
        // super(...) is in the struct literal above
        this.initComponents();
        jcall!(this.getJFileChooser1()).setMultiSelectionEnabled(true);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn new_struct2(mut parent: Option<Rc<RefCell<Frame>>>, mut modal: bool) -> Self {
        let mut this = Self {
            base: JDialog::new_struct2(parent.clone(), modal.clone()),
            logUtil: None,
            finishedListenerInterface: None,
            jFileChooser1: None,
        };
        this.logUtil = LogUtil::getInstance();
        // super(...) is in the struct literal above
        this.initComponents();
        jcall!(this.getJFileChooser1()).setMultiSelectionEnabled(true);
        this
    }

    pub fn new2(mut parent: Option<Rc<RefCell<Frame>>>, mut modal: bool) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct2(parent, modal))))
    }
    

    pub fn addFinishedListener(&mut self, mut finishedListenerInterface: Option<Rc<RefCell<dyn FileJDialogListenerInterface>>>) {
        self.finishedListenerInterface = finishedListenerInterface.clone();
    }
    

    pub fn initComponents(&mut self) {
        self.jFileChooser1 = JFileChooser::new();
        { let java_arguments = (unsafe { crate::javax::swing::WindowConstants::WindowConstants_DISPOSE_ON_CLOSE.clone() }.clone(),); self.setDefaultCloseOperation(java_arguments.0) };
        jcall!(self.jFileChooser1).addActionListener(FileJDialogAnonymous2::new(self as *const Self as *mut Self, None));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.getContentPane());
        jcall!(self.getContentPane()).setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addContainerGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())).add(self.jFileChooser1.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addContainerGap()));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addContainerGap()).add(self.jFileChooser1.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), 357, ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addContainerGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())));
        self.pack();
    }
    

    pub fn jFileChooser1ActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (format!("{}{}", String::from("Starting Action Command: "), jcall!(evt).getActionCommand()), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("ActionPerformed"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut files: Vec<Option<Rc<RefCell<File>>>> = jcall!(self.getJFileChooser1()).getSelectedFiles();
        if match (&({ let java_value = jcall!(evt).getActionCommand(); java_value }), &({ let java_field = jcall!(self.getJFileChooser1()).CANCEL_SELECTION.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.setVisible(false);
        }
        if match (&({ let java_value = jcall!(evt).getActionCommand(); java_value }), &({ let java_field = jcall!(self.getJFileChooser1()).APPROVE_SELECTION.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            if !files.is_empty() && (files.len() as i32) > 0 {
                jcall!(self.finishedListenerInterface).onFiles(files.clone());
            }
        }
    }
    

    pub fn main(mut args: Vec<String>) {
        EventQueue::invokeLater(FileJDialogAnonymous1::new());
    }
    

    pub fn getJFileChooser1(&mut self) -> Option<Rc<RefCell<JFileChooser>>> {
        return self.jFileChooser1.clone();
    }
    

    pub fn setJFileChooser1(&mut self, mut jFileChooser1: Option<Rc<RefCell<JFileChooser>>>) {
        self.jFileChooser1 = jFileChooser1.clone();
    }
}
impl std::ops::Deref for FileJDialog {
    type Target = JDialog;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for FileJDialog {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct FileJDialogAnonymous1 {
    pub base: ARunnable,
}


impl FileJDialogAnonymous1 {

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
            jcall!(FileJDialog::new2(JFrame::new(), true)).setVisible(true);
        }
}
impl std::ops::Deref for FileJDialogAnonymous1 {
    type Target = ARunnable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for FileJDialogAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::thread::ARunnable::ARunnableDyn for FileJDialogAnonymous1 {
    fn as_ARunnable(&self) -> &crate::org::allbinary::thread::ARunnable::ARunnable { &self.base }
    fn as_ARunnable_mut(&mut self) -> &mut crate::org::allbinary::thread::ARunnable::ARunnable { &mut self.base }
}
impl crate::Runnable for FileJDialogAnonymous1 {
    fn run(&mut self) { Self::run(self) }
}


pub struct FileJDialogAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut FileJDialog,
    pub jouter_rc: Option<Rc<RefCell<FileJDialog>>>,
}


impl FileJDialogAnonymous2 {

    pub fn new_struct(jouter: *mut FileJDialog, jouter_rc: Option<Rc<RefCell<FileJDialog>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut FileJDialog, jouter_rc: Option<Rc<RefCell<FileJDialog>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).jFileChooser1ActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for FileJDialogAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for FileJDialogAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



