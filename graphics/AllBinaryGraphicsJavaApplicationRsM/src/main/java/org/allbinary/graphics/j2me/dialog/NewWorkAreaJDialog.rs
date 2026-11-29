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
// package org.allbinary.graphics.j2me.dialog
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::*;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::*;
use crate::org::allbinary::graphics::j2me::GraphicsException::GraphicsException;
use crate::org::allbinary::graphics::j2me::MyFrame::MyFrame;
use crate::org::allbinary::graphics::j2me::workarea::WorkAreaJPanel::WorkAreaJPanel;
use crate::org::allbinary::graphics::j2me::workarea::WorkAreaJPanelInterface::WorkAreaJPanelInterface;
// use crate::java::awt::Frame::Frame;
// use crate::java::awt::event::WindowAdapter::WindowAdapter;
// use crate::java::awt::event::WindowEvent::WindowEvent;
// use crate::javax::swing::JDialog::JDialog;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct NewWorkAreaJDialog {
    pub base: JDialog,
    pub parent: Option<Rc<RefCell<MyFrame>>>,
    pub dimension: Option<Rc<RefCell<Dimension>>>,
    pub xSizeJTextField: Option<Rc<RefCell<JTextField>>>,
    pub ySizeJTextField: Option<Rc<RefCell<JTextField>>>,
    pub nameJTextField: Option<Rc<RefCell<JTextField>>>,
}


impl NewWorkAreaJDialog {
    

    pub fn new_struct(mut parent: Option<Rc<RefCell<MyFrame>>>, mut modal: bool, mut dimension: Option<Rc<RefCell<Dimension>>>, mut newName: String) -> Self {
        let mut this = Self {
            base: JDialog::new_struct2((parent).clone() /* as Frame */, modal.clone()),
            parent: None,
            dimension: None,
            xSizeJTextField: None,
            ySizeJTextField: None,
            nameJTextField: None,
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut parent: Option<Rc<RefCell<MyFrame>>>, mut modal: bool, mut dimension: Option<Rc<RefCell<Dimension>>>, mut newName: String) -> Option<Rc<RefCell<Self>>> {
        let this = Some(Rc::new(RefCell::new(Self::new_struct(parent.clone(), modal.clone(), dimension.clone(), newName.clone()))));
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(this).initComponents();
            jcall!(this).parent = parent.clone();
            jcall!(this).xSizeJTextField = JTextField::new(String::from("12"));
            jcall!(this).ySizeJTextField = JTextField::new(String::from("12"));
            jcall!(this).nameJTextField = JTextField::new(newName.clone());
            jcall!(this).dimension = dimension.clone();
            let mut submitButton: Option<Rc<RefCell<JButton>>> = JButton::new(String::from("Ok"));
            jcall!(submitButton).addActionListener(NewWorkAreaJDialogAnonymous2::new(Option::as_ref(&this).expect("outer object").as_ptr(), this.clone()));
            jcall!(this).setSize(150, 100);
            jcall!(jcall!(this).getContentPane()).setLayout(GridLayout::new(5, 2));
            jcall!(jcall!(this).getContentPane()).add(JLabel::new(String::from("Please enter")));
            jcall!(jcall!(this).getContentPane()).add(JLabel::new(String::from(" the size.")));
            jcall!(jcall!(this).getContentPane()).add(JLabel::new(String::from("Name:")));
            jcall!(jcall!(this).getContentPane()).add(jcall!(this).nameJTextField.clone());
            jcall!(jcall!(this).getContentPane()).add(JLabel::new(String::from("X: ")));
            jcall!(jcall!(this).getContentPane()).add(jcall!(this).xSizeJTextField.clone());
            jcall!(jcall!(this).getContentPane()).add(JLabel::new(String::from("Y: ")));
            jcall!(jcall!(this).getContentPane()).add(jcall!(this).ySizeJTextField.clone());
            jcall!(jcall!(this).getContentPane()).add(submitButton.clone());
            jcall!(this).show();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            panic!("{:?}", e);
            }
        }
        this
    }
    

    // throws Exception
    pub fn disposeNewDialog(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut canvasWidth: Option<i32> = Some((jcall!(self.xSizeJTextField).getText()) as i32);
            let mut canvasHeight: Option<i32> = Some((jcall!(self.ySizeJTextField).getText()) as i32);
            let mut newName: String = jcall!(self.nameJTextField).getText();
            if false {
                panic!("{:?}", { let java_exception = GraphicsException::new3_String_String_String(String::from("No Name"), None /* Java this: a &mut self method has no Rc of itself */, String::from("disposeNewDialog")); let java_text = format!("{}: {}", "GraphicsException", jcall!(java_exception).getMessage()); crate::java::lang::Exception::java_exception_with_object(java_text, crate::java_into_object(java_exception)) });
            }
            let mut workAreaJPanel: Option<Rc<RefCell<WorkAreaJPanel>>> = WorkAreaJPanel::new4(newName.clone(), self.dimension.clone(), ((canvasWidth).unwrap() as i32), ((canvasHeight).unwrap() as i32));
            jcall!(workAreaJPanel).setLayout(GridLayout::new(1, 1));
            jcall!(self.parent).add((workAreaJPanel).clone().map(|reference| reference as Rc<RefCell<dyn WorkAreaJPanelInterface>>));
            self.dispose();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            panic!("{:?}", e);
            }
        }
    }
    

    pub fn initComponents(&mut self) {
        self.addWindowListener(NewWorkAreaJDialogAnonymous1::new(self as *const Self as *mut Self, None));
        self.pack();
    }
    

    pub fn closeDialog(&mut self, mut evt: Option<Rc<RefCell<WindowEvent>>>) {
        self.setVisible(false);
        self.dispose();
    }
    

    pub fn main(mut args: Vec<String>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(NewWorkAreaJDialog::new(MyFrame::new(), true, Dimension::new(100, 100), String::from("testing"))).show();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            }
        }
    }
}
impl std::ops::Deref for NewWorkAreaJDialog {
    type Target = JDialog;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NewWorkAreaJDialog {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct NewWorkAreaJDialogAnonymous1 {
    pub base: WindowAdapter,
    pub jouter: *mut NewWorkAreaJDialog,
    pub jouter_rc: Option<Rc<RefCell<NewWorkAreaJDialog>>>,
}


impl NewWorkAreaJDialogAnonymous1 {

    pub fn new_struct(jouter: *mut NewWorkAreaJDialog, jouter_rc: Option<Rc<RefCell<NewWorkAreaJDialog>>>) -> Self {
        let mut this = Self {
            base: WindowAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut NewWorkAreaJDialog, jouter_rc: Option<Rc<RefCell<NewWorkAreaJDialog>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn windowClosing(&mut self, mut evt: Option<Rc<RefCell<WindowEvent>>>) {
            (unsafe { &mut *self.jouter }).closeDialog(evt.clone());
        }
}
impl std::ops::Deref for NewWorkAreaJDialogAnonymous1 {
    type Target = WindowAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NewWorkAreaJDialogAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct NewWorkAreaJDialogAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut NewWorkAreaJDialog,
    pub jouter_rc: Option<Rc<RefCell<NewWorkAreaJDialog>>>,
}


impl NewWorkAreaJDialogAnonymous2 {

    pub fn new_struct(jouter: *mut NewWorkAreaJDialog, jouter_rc: Option<Rc<RefCell<NewWorkAreaJDialog>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut NewWorkAreaJDialog, jouter_rc: Option<Rc<RefCell<NewWorkAreaJDialog>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                (unsafe { &mut *self.jouter }).disposeNewDialog();
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                }
            }
        }
}
impl std::ops::Deref for NewWorkAreaJDialogAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NewWorkAreaJDialogAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



