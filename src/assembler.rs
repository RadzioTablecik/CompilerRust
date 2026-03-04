use std::{
    collections::{HashMap, HashSet, VecDeque}, fmt::Display
};

use crate::ast::*;

use Register::*;

#[derive(Debug, Clone)]
pub enum CompilerError {
    UndeclaredVariable(String, usize),
    UndeclaredProcedure(String, usize),
    IncorrectUseOfVariable(String, usize),
    ModifyingImmutableVariable(String, usize),
    IndexOutOfBounds(String, usize),
    ArrayUsedAsIndex(String, usize),
    WrongArgumentType(String, usize),
    DuplicateVariableDeclaration(String, usize),
    DuplicateProcedureDeclaration(String, usize),
    RecursiveProcedureCall(String, usize),
    WrongNumberOfArguments(String, usize),
}

impl CompilerError {
    pub fn get_byte(&self) -> usize {
        match self {
            CompilerError::UndeclaredVariable(_, line) => *line,
            CompilerError::UndeclaredProcedure(_, line) => *line,
            CompilerError::IncorrectUseOfVariable(_, line) => *line,
            CompilerError::ModifyingImmutableVariable(_, line) => *line,
            CompilerError::IndexOutOfBounds(_, line) => *line,
            CompilerError::ArrayUsedAsIndex(_, line) => *line,
            CompilerError::WrongArgumentType(_, line) => *line,
            CompilerError::DuplicateVariableDeclaration(_, line) => *line,
            CompilerError::DuplicateProcedureDeclaration(_, line) => *line,
            CompilerError::RecursiveProcedureCall(_, line) => *line,
            CompilerError::WrongNumberOfArguments(_, line) => *line,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Register {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

impl Display for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            A => write!(f, "a"),
            B => write!(f, "b"),
            C => write!(f, "c"),
            D => write!(f, "d"),
            E => write!(f, "e"),
            F => write!(f, "f"),
            G => write!(f, "g"),
            H => write!(f, "h"),
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Instruction {
    Read,
    Write,
    Load(Register),
    Store(Register),
    Add(Register),
    Sub(Register),
    Swp(Register),
    Rst(Register),
    Inc(Register),
    Dec(Register),
    Shl(Register),
    Shr(Register),
    Jump(i64),
    Jpos(i64),
    Jzero(i64),
    Halt,
    Mul,
    Div,
    Mod,
}

impl Instruction {
    fn len(&self) -> u64 {
        match self {
            Instruction::Mul => 21,
            Instruction::Div => 31,
            Instruction::Mod => 31,
            _ => 1,
        }
    }
}

#[derive(Debug)]
enum VariableVariant {
    Atomic(u64),
    Table(u64, u64, u64, u64),
}

#[derive(Debug, Clone)]
struct ProcedureBuilder {
    name: String,
    declared_arguments: Vec<ArgumentsDeclarationVariant>,
    declarations: Option<Declarations>,
    commands: Commands,
}

impl ProcedureBuilder {
    pub fn new(procedure: Procedure) -> ProcedureBuilder {
        let mut pb = ProcedureBuilder {
            name: procedure.0.0.0,
            declared_arguments: procedure.0 .1,
            declarations: procedure.1,
            commands: procedure.2,
        };
        pb.rename_commands();
        pb
    }
    fn rename_commands(&mut self){
        let new_commands: Vec<Command> = self.commands
            .iter()
            .cloned()
            .map(|com| self.rename_command(com))
            .collect();
        self.commands = new_commands;
    }
    fn rename_command(&self, command: Command) -> Command {
        match command {
            Command::Assign(id, expression) => {
                let new_id = self.rename_indentifier(id);
                let new_expression = match expression {
                    Expression::Val(value) => {
                        let new_value = self.rename_value(value);
                        Expression::Val(new_value)
                    }
                    Expression::Add(value0, value1) => {
                        let new_value0 = self.rename_value(value0);
                        let new_value1 = self.rename_value(value1);
                        Expression::Add(new_value0, new_value1)
                    }
                    Expression::Substract(value0, value1) => {
                        let new_value0 = self.rename_value(value0);
                        let new_value1 = self.rename_value(value1);
                        Expression::Substract(new_value0, new_value1)
                    }
                    Expression::Multiply(value0, value1) => {
                        let new_value0 = self.rename_value(value0);
                        let new_value1 = self.rename_value(value1);
                        Expression::Multiply(new_value0, new_value1)
                    }
                    Expression::Divide(value0, value1) => {
                        let new_value0 = self.rename_value(value0);
                        let new_value1 = self.rename_value(value1);
                        Expression::Divide(new_value0, new_value1)
                    }
                    Expression::Modulo(value0, value1) => {
                        let new_value0 = self.rename_value(value0);
                        let new_value1 = self.rename_value(value1);
                        Expression::Modulo(new_value0, new_value1)
                    }
                };
                Command::Assign(new_id, new_expression)
            }
            Command::If(condition, commands, else_commands) => {
                let new_condition = self.rename_condition(condition);
                let new_commands: Vec<Command> = commands
                    .iter()
                    .cloned()
                    .map(|com| self.rename_command(com))
                    .collect();
                let new_else_condition: Option<Vec<Command>> = else_commands.map(|else_commands| else_commands
                    .iter()
                    .cloned()
                    .map(|com| self.rename_command(com))
                    .collect());
                Command::If(new_condition, new_commands, new_else_condition)
            }
            Command::While(condition, commands) => {
                let new_condition = self.rename_condition(condition);
                let new_commands: Vec<Command> = commands
                    .iter()
                    .cloned()
                    .map(|com| self.rename_command(com))
                    .collect();
                Command::While(new_condition, new_commands)
            }
            Command::Repeat(commands, condition) => {
                let new_condition = self.rename_condition(condition);
                let new_commands: Vec<Command> = commands
                    .iter()
                    .cloned()
                    .map(|com| self.rename_command(com))
                    .collect();
                Command::Repeat(new_commands, new_condition)
            }
            Command::ForUp(pidentifier, value_from, value_to, commands) => {
                let new_pidentifier = (format!("{}@{}", pidentifier.0, self.name), pidentifier.1);
                let new_value_from = self.rename_value(value_from);
                let new_value_to = self.rename_value(value_to);
                let new_commands: Vec<Command> = commands
                    .iter()
                    .cloned()
                    .map(|com| self.rename_command(com))
                    .collect();
                Command::ForUp(new_pidentifier, new_value_from, new_value_to, new_commands)
            }
            Command::ForDown(pidentifier, value_from, value_to, commands) => {
                let new_pidentifier = (format!("{}@{}", pidentifier.0, self.name), pidentifier.1);
                let new_value_from = self.rename_value(value_from);
                let new_value_to = self.rename_value(value_to);
                let new_commands: Vec<Command> = commands
                    .iter()
                    .cloned()
                    .map(|com| self.rename_command(com))
                    .collect();
                Command::ForDown(new_pidentifier, new_value_from, new_value_to, new_commands)
            }
            Command::ProcCall((name, arguments)) => {
                let new_arguments: Vec<(String, usize)> = arguments.iter().map(|arg| (format!("{}@{}", arg.0, self.name), arg.1)).collect();
                Command::ProcCall((name, new_arguments))
            },
            Command::Read(identifier) => {
                let new_identifier = self.rename_indentifier(identifier);
                Command::Read(new_identifier)
            },
            Command::Write(value) => {
                let new_value = self.rename_value(value);
                Command::Write(new_value)
            },
        }
    }
    fn rename_condition(&self, condition: Condition) -> Condition {
        match condition {
            Condition::Equal(value0, value1) => {
                let new_value0 = self.rename_value(value0);
                let new_value1 = self.rename_value(value1);
                Condition::Equal(new_value0, new_value1)
            }
            Condition::NotEqual(value0, value1) => {
                let new_value0 = self.rename_value(value0);
                let new_value1 = self.rename_value(value1);
                Condition::NotEqual(new_value0, new_value1)
            }
            Condition::Greater(value0, value1) => {
                let new_value0 = self.rename_value(value0);
                let new_value1 = self.rename_value(value1);
                Condition::Greater(new_value0, new_value1)
            }
            Condition::Lower(value0, value1) => {
                let new_value0 = self.rename_value(value0);
                let new_value1 = self.rename_value(value1);
                Condition::Lower(new_value0, new_value1)
            }
            Condition::GreaterOrEqual(value0, value1) => {
                let new_value0 = self.rename_value(value0);
                let new_value1 = self.rename_value(value1);
                Condition::GreaterOrEqual(new_value0, new_value1)
            }
            Condition::LowerOrEqual(value0, value1) => {
                let new_value0 = self.rename_value(value0);
                let new_value1 = self.rename_value(value1);
                Condition::LowerOrEqual(new_value0, new_value1)
            }
        }
    }
    fn rename_value(&self, value: Value) -> Value {
        match value {
            Value::Num(_) => value.clone(),
            Value::Id(id) => Value::Id(self.rename_indentifier(id)),
        }
    }
    fn rename_indentifier(&self, identifier: Identifier) -> Identifier {
        match identifier {
            Identifier::Base(id) => Identifier::Base((format!("{}@{}", id.0, self.name), id.1)),
            Identifier::NumIndexed(id, num) => {
                Identifier::NumIndexed((format!("{}@{}", id.0, self.name), id.1), num)
            }
            Identifier::PidIndexed(id, index_id) => Identifier::PidIndexed(
                (format!("{}@{}", id.0, self.name), id.1),
                (format!("{}@{}", index_id.0, self.name), id.1),
            ),
        }
    }
}

#[derive(Debug)]
pub struct Assembler {
    pseudo_assembly: Vec<Instruction>,
    procedures: HashMap<String, ProcedureBuilder>,
    memory: HashMap<String, VariableVariant>,
    initialisated_variables: HashSet<String>,
    immutable_variables: HashSet<String>,
    memory_pointer: u64,
    ast: Program,
}

impl Assembler {
    pub fn new(ast: Program) -> Result<Assembler, CompilerError> {
        let mut procedures: HashMap<String, ProcedureBuilder> = HashMap::new();
        if let Some(procedures_ast) = ast.0.clone() {
            for procedure in procedures_ast {
                if procedures.insert(procedure.0.0.0.clone(), ProcedureBuilder::new(procedure.clone())).is_some() {
                    Err(CompilerError::DuplicateProcedureDeclaration(procedure.0.0.0.clone(), procedure.0.0.1.clone()))?;
                }
            }
        }
        let mut memory_pointer: u64 = 0;
        let mut memory: HashMap<String, VariableVariant> = HashMap::new();
        if let Some(vars) = ast.1 .0.clone() {
            for var in vars {
                match var {
                    DeclarationVariant::Base(id) => {
                        memory.insert(id.0, VariableVariant::Atomic(memory_pointer));
                        memory_pointer += 1;
                    }
                    DeclarationVariant::NumIndexed(id, start, stop) => {
                        let size: u64 = stop - start + 1;
                        memory.insert(id.0, VariableVariant::Table(memory_pointer, size, start, stop));
                        memory_pointer += size;
                    }
                }
            }
        }
        Ok(Assembler {
            pseudo_assembly: vec![],
            procedures,
            memory,
            immutable_variables: HashSet::new(),
            memory_pointer,
            ast,
            initialisated_variables: HashSet::new(),
        })
    }
    pub fn assemble(&self) -> String {
        let mut assembly: Vec<String> = Vec::new();
        for instruction in &self.pseudo_assembly {
            match instruction {
                Instruction::Read => assembly.push("READ\n".to_string()),
                Instruction::Write => assembly.push("WRITE\n".to_string()),
                Instruction::Load(register) => assembly.push(format!("RLOAD {register}\n")),
                Instruction::Store(register) => assembly.push(format!("RSTORE {register}\n")),
                Instruction::Add(register) => assembly.push(format!("ADD {register}\n")),
                Instruction::Sub(register) => assembly.push(format!("SUB {register}\n")),
                Instruction::Swp(register) => assembly.push(format!("SWP {register}\n")),
                Instruction::Rst(register) => assembly.push(format!("RST {register}\n")),
                Instruction::Inc(register) => assembly.push(format!("INC {register}\n")),
                Instruction::Dec(register) => assembly.push(format!("DEC {register}\n")),
                Instruction::Shl(register) => assembly.push(format!("SHL {register}\n")),
                Instruction::Shr(register) => assembly.push(format!("SHR {register}\n")),
                Instruction::Jump(offset) => {
                    assembly.push(format!("JUMP {}\n", offset + assembly.len() as i64))
                }
                Instruction::Jpos(offset) => {
                    assembly.push(format!("JPOS {}\n", offset + assembly.len() as i64))
                }
                Instruction::Jzero(offset) => {
                    assembly.push(format!("JZERO {}\n", offset + assembly.len() as i64))
                }
                Instruction::Halt => assembly.push("HALT\n".to_string()),
                Instruction::Mul => {
                    assembly.push("RST d\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push(format!("JZERO {}\n", assembly.len() + 16));
                    assembly.push("SHR a\n".to_string());
                    assembly.push("SHL a\n".to_string());
                    assembly.push("SWP e\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push("SUB e\n".to_string());
                    assembly.push(format!("JZERO {}\n", assembly.len() + 5));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD d\n".to_string());
                    assembly.push("ADD b\n".to_string());
                    assembly.push("SWP d\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("SHL b\n".to_string());
                    assembly.push("SHR c\n".to_string());
                    assembly.push(format!("JUMP {}\n", assembly.len() - 17));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD d\n".to_string());

                }
                Instruction::Div => {
                    assembly.push("RST d\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push(format!("JZERO {}\n", assembly.len() + 26));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push("SUB b\n".to_string());
                    assembly.push(format!("JPOS {}\n", assembly.len() + 22));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push("SWP e\n".to_string());
                    assembly.push("RST f\n".to_string());
                    assembly.push("INC f\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD e\n".to_string());
                    assembly.push("SUB b\n".to_string());
                    assembly.push(format!("JPOS {}\n", assembly.len() + 12));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD b\n".to_string());
                    assembly.push("SUB e\n".to_string());
                    assembly.push("SWP b\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD d\n".to_string());
                    assembly.push("ADD f\n".to_string());
                    assembly.push("SWP d\n".to_string());
                    assembly.push("SHL e\n".to_string());
                    assembly.push("SHL f\n".to_string());
                    assembly.push(format!("JUMP {}\n", assembly.len() - 14));
                    assembly.push(format!("JUMP {}\n", assembly.len() - 24));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD d\n".to_string());
                }
                Instruction::Mod => {
                    assembly.push("RST d\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push(format!("JZERO {}\n", assembly.len() + 26));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push("SUB b\n".to_string());
                    assembly.push(format!("JPOS {}\n", assembly.len() + 22));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD c\n".to_string());
                    assembly.push("SWP e\n".to_string());
                    assembly.push("RST f\n".to_string());
                    assembly.push("INC f\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD e\n".to_string());
                    assembly.push("SUB b\n".to_string());
                    assembly.push(format!("JPOS {}\n", assembly.len() + 12));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD b\n".to_string());
                    assembly.push("SUB e\n".to_string());
                    assembly.push("SWP b\n".to_string());
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD d\n".to_string());
                    assembly.push("ADD f\n".to_string());
                    assembly.push("SWP d\n".to_string());
                    assembly.push("SHL e\n".to_string());
                    assembly.push("SHL f\n".to_string());
                    assembly.push(format!("JUMP {}\n", assembly.len() - 14));
                    assembly.push(format!("JUMP {}\n", assembly.len() - 24));
                    assembly.push("RST a\n".to_string());
                    assembly.push("ADD b\n".to_string());
                }
            }
        }
        let mut assembled = "".to_string();
        for i in assembly {
            assembled += &i;
        }
        assembled
    }
    pub fn construct(&mut self) -> Result<(), CompilerError>{
        self.construct_main()?;
        self.pseudo_assembly.push(Instruction::Halt);
        Ok(())
    }
    fn construct_main(&mut self) -> Result<(), CompilerError>{
        let commands = self.ast.1 .1.clone();
        let mut constructed_commands: Vec<Vec<Instruction>> = vec![];
        for command in commands {
            constructed_commands.push(self.construct_command(command)?)
        }
        for command in constructed_commands {
            self.pseudo_assembly.extend(command);
        }
        Ok(())
    }
    fn construct_command(&mut self, command: Command) -> Result<Vec<Instruction>, CompilerError> {
        match command {
            Command::Assign(identifier, expression) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                let id = match identifier.clone() {
                    Identifier::Base(id) => id,
                    Identifier::NumIndexed(id, _) => id,
                    Identifier::PidIndexed(id, _) => id,
                };
                self.check_if_immutable(identifier.clone())?;
                self.initialisated_variables.insert(id.0.clone());
                instructions.extend(self.get_pointer_from_identifier(identifier)?);
                instructions.push(Instruction::Swp(G));
                instructions.push(Instruction::Rst(A));
                instructions.push(Instruction::Add(G));
                instructions.extend(self.construct_expression(expression)?);
                instructions.push(Instruction::Store(G));
                Ok(instructions)
            }
            Command::If(condition, commands, else_commands) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                let mut sub_instuctions: Vec<Instruction> = Vec::new();
                for command in commands {
                    sub_instuctions.extend(self.construct_command(command)?);
                }
                let sub_instructions_length: u64 = sub_instuctions.iter().map(|i| i.len()).sum();
                let mut sub_else_instuctions: Vec<Instruction> = Vec::new();
                if let Some(else_commands) = else_commands {
                    for command in else_commands {
                        sub_else_instuctions.extend(self.construct_command(command)?);
                    }
                }
                let sub_else_instruction_length: u64 =
                    sub_else_instuctions.iter().map(|i| i.len()).sum();
                match condition {
                    Condition::Equal(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(C));
                        cond_instructions.push(Instruction::Rst(A));
                        cond_instructions.push(Instruction::Add(C));
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 5));
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.push(Instruction::Sub(C));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 2));

                        instructions.extend(cond_instructions);
                        instructions.extend(sub_instuctions);
                        instructions
                            .push(Instruction::Jump(sub_else_instruction_length as i64 + 1));
                        instructions.extend(sub_else_instuctions);
                    }
                    Condition::NotEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(C));
                        cond_instructions.push(Instruction::Rst(A));
                        cond_instructions.push(Instruction::Add(C));
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_else_instruction_length as i64 + 5));
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.push(Instruction::Sub(C));
                        cond_instructions
                            .push(Instruction::Jpos(sub_else_instruction_length as i64 + 2));

                        instructions.extend(cond_instructions);
                        instructions.extend(sub_else_instuctions);
                        instructions.push(Instruction::Jump(sub_instructions_length as i64 + 1));
                        instructions.extend(sub_instuctions);
                    }
                    Condition::Greater(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_else_instruction_length as i64 + 2));

                        instructions.extend(cond_instructions);
                        instructions.extend(sub_else_instuctions);
                        instructions.push(Instruction::Jump(sub_instructions_length as i64 + 1));
                        instructions.extend(sub_instuctions);
                    }
                    Condition::Lower(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_else_instruction_length as i64 + 2));

                        instructions.extend(cond_instructions);
                        instructions.extend(sub_else_instuctions);
                        instructions.push(Instruction::Jump(sub_instructions_length as i64 + 1));
                        instructions.extend(sub_instuctions);
                    }
                    Condition::GreaterOrEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 2));

                        instructions.extend(cond_instructions);
                        instructions.extend(sub_instuctions);
                        instructions
                            .push(Instruction::Jump(sub_else_instruction_length as i64 + 1));
                        instructions.extend(sub_else_instuctions);
                    }
                    Condition::LowerOrEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_1)?);
                        //cond_instructions.push(Instruction::Put(B));
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 2));

                        instructions.extend(cond_instructions);
                        instructions.extend(sub_instuctions);
                        instructions
                            .push(Instruction::Jump(sub_else_instruction_length as i64 + 1));
                        instructions.extend(sub_else_instuctions);
                    }
                }
                Ok(instructions)
            }
            Command::While(condition, commands) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                let mut sub_instuctions: VecDeque<Instruction> = VecDeque::new();
                for command in commands {
                    sub_instuctions.extend(self.construct_command(command)?);
                }
                let sub_instructions_length: u64 = sub_instuctions.iter().map(|i| i.len()).sum();
                let cond_instructions = match condition {
                    //test
                    Condition::Equal(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(C));
                        cond_instructions.push(Instruction::Rst(A));
                        cond_instructions.push(Instruction::Add(C));
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 6));
                        cond_instructions.push(Instruction::Rst(A));
                        cond_instructions.push(Instruction::Add(B));
                        cond_instructions.push(Instruction::Sub(C));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 3));
                        cond_instructions
                    }
                    //test
                    Condition::NotEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(C));
                        cond_instructions.push(Instruction::Rst(A));
                        cond_instructions.push(Instruction::Add(C));
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions.push(Instruction::Jpos(6));
                        cond_instructions.push(Instruction::Rst(A));
                        cond_instructions.push(Instruction::Add(B));
                        cond_instructions.push(Instruction::Sub(C));
                        cond_instructions.push(Instruction::Jpos(2));
                        cond_instructions
                            .push(Instruction::Jump(sub_instructions_length as i64 + 2));
                        cond_instructions
                    }
                    Condition::Greater(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions.push(Instruction::Jpos(2));
                        cond_instructions
                            .push(Instruction::Jump(sub_instructions_length as i64 + 2));
                        cond_instructions
                    }
                    Condition::Lower(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions.push(Instruction::Jpos(2));
                        cond_instructions
                            .push(Instruction::Jump(sub_instructions_length as i64 + 2));
                        cond_instructions
                    }
                    Condition::GreaterOrEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 2));
                        cond_instructions
                    }
                    Condition::LowerOrEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions
                            .push(Instruction::Jpos(sub_instructions_length as i64 + 2));
                        cond_instructions
                    }
                };
                let cond_instructions_length: u64 = cond_instructions.iter().map(|i| i.len()).sum();
                instructions.extend(cond_instructions);
                instructions.extend(sub_instuctions);
                instructions.push(Instruction::Jump(
                    -((sub_instructions_length + cond_instructions_length) as i64),
                ));
                Ok(instructions)
            }
            Command::Repeat(commands, condition) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                let mut sub_instuctions: VecDeque<Instruction> = VecDeque::new();
                for command in commands {
                    sub_instuctions.extend(self.construct_command(command)?);
                }
                let sub_instructions_length: u64 = sub_instuctions.iter().map(|i| i.len()).sum();

                let cond_instructions = match condition {
                    Condition::Equal(value_0, value_1) => {
                        let mut cond = Vec::new();
                        cond.extend(self.extract_value(value_0)?);
                        cond.push(Instruction::Swp(B));
                        cond.push(Instruction::Rst(A)); // Czyścimy po SWP dla bezpieczeństwa
                        cond.extend(self.extract_value(value_1)?);
                        cond.push(Instruction::Swp(C));
                        cond.push(Instruction::Rst(A));

                        // Liczymy długość instrukcji przygotowawczych (extract_value + SWP + RST)
                        let setup_len = cond.iter().map(|i| i.len()).sum::<u64>() as i64;

                        // Test 1: C - B > 0?
                        cond.push(Instruction::Rst(A));
                        cond.push(Instruction::Add(C));
                        cond.push(Instruction::Sub(B));
                        // Offset: -(ciało + setup + 3 instrukcje testu)
                        let back_1 = -(sub_instructions_length as i64 + setup_len + 3);
                        cond.push(Instruction::Jpos(back_1));

                        // Test 2: B - C > 0?
                        cond.push(Instruction::Rst(A));
                        cond.push(Instruction::Add(B));
                        cond.push(Instruction::Sub(C));
                        // Offset: -(ciało + setup + 4 (test1) + 3 (test2))
                        let back_2 = -(sub_instructions_length as i64 + setup_len + 7);
                        cond.push(Instruction::Jpos(back_2));

                        cond
                    }
                    Condition::NotEqual(value_0, value_1) => {
                        let mut cond = Vec::new();
                        cond.extend(self.extract_value(value_0)?);
                        cond.push(Instruction::Swp(B));
                        cond.push(Instruction::Rst(A));
                        cond.extend(self.extract_value(value_1)?);
                        cond.push(Instruction::Swp(C));
                        cond.push(Instruction::Rst(A));

                        // Liczymy długość ładowania (extract_value + SWP + RST)
                        let setup_len = cond.iter().map(|i| i.len()).sum::<u64>() as i64;

                        // Test 1: C - B > 0? (Jeśli tak, to są nierówne -> wyjdź z pętli)
                        cond.push(Instruction::Rst(A));
                        cond.push(Instruction::Add(C));
                        cond.push(Instruction::Sub(B));
                        cond.push(Instruction::Jpos(6)); // Skok do przodu (nad Testem 2 i Jumpem wstecz)

                        // Test 2: B - C > 0? (Jeśli tak, to są nierówne -> wyjdź z pętli)
                        cond.push(Instruction::Rst(A));
                        cond.push(Instruction::Add(B));
                        cond.push(Instruction::Sub(C));
                        cond.push(Instruction::Jpos(2)); // Skok do przodu (nad Jumpem wstecz)

                        // Jeśli doszliśmy tutaj, to znaczy że B == C.
                        // Musimy powtórzyć pętlę (Jump wstecz na początek).
                        // Offset: -(ciało + setup + 3 (test1) + 1 (Jpos1) + 3 (test2) + 1 (Jpos2))
                        let back_jump = -(sub_instructions_length as i64 + setup_len + 8);
                        cond.push(Instruction::Jump(back_jump));

                        cond
                    }
                    Condition::Greater(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions.push(Instruction::Jpos(2));
                        let cond_instructions_length: u64 =
                            cond_instructions.iter().map(|i| i.len()).sum();
                        cond_instructions.push(Instruction::Jump(
                            -((cond_instructions_length + sub_instructions_length) as i64),
                        ));
                        cond_instructions
                    }
                    Condition::Lower(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Sub(B));
                        cond_instructions.push(Instruction::Jpos(2));
                        let cond_instructions_length: u64 =
                            cond_instructions.iter().map(|i| i.len()).sum();
                        cond_instructions.push(Instruction::Jump(
                            -((cond_instructions_length + sub_instructions_length) as i64),
                        ));
                        cond_instructions
                    }
                    Condition::GreaterOrEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Sub(B));
                        let cond_instructions_length: u64 =
                            cond_instructions.iter().map(|i| i.len()).sum();
                        cond_instructions.push(Instruction::Jpos(
                            -((cond_instructions_length + sub_instructions_length) as i64),
                        ));
                        cond_instructions
                    }
                    Condition::LowerOrEqual(value_0, value_1) => {
                        let mut cond_instructions: Vec<Instruction> = Vec::new();
                        cond_instructions.extend(self.extract_value(value_1)?);
                        cond_instructions.push(Instruction::Swp(B));
                        cond_instructions.extend(self.extract_value(value_0)?);
                        cond_instructions.push(Instruction::Sub(B));
                        let cond_instructions_length: u64 =
                            cond_instructions.iter().map(|i| i.len()).sum();
                        cond_instructions.push(Instruction::Jpos(
                            -((cond_instructions_length + sub_instructions_length) as i64),
                        ));
                        cond_instructions
                    }
                };
                instructions.extend(sub_instuctions);
                instructions.extend(cond_instructions);
                Ok(instructions)
            }

            Command::ForUp(iterator, valueFrom, valueTo, commands) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                let mut sub_instructions: VecDeque<Instruction> = VecDeque::new();
                let mut for_instructions: Vec<Instruction> = Vec::new();

                //steps counter
                let steps_pointer: u64 = self.memory_pointer;
                self.memory.insert(format!("{}@forSteps", iterator.0), VariableVariant::Atomic(steps_pointer));
                self.memory_pointer += 1;
                //iterator
                let iterator_pointer: u64 = self.memory_pointer;
                self.memory.insert(format!("{}", iterator.0), VariableVariant::Atomic(iterator_pointer));
                self.immutable_variables.insert(format!("{}", iterator.0));
                self.initialisated_variables.insert(format!("{}", iterator.0));
                self.memory_pointer += 1;

                for command in commands {
                    sub_instructions.extend(self.construct_command(command)?);
                }
                let sub_instructions_length: u64 = sub_instructions.iter().map(|i| i.len()).sum();

                let mut get_iterator_instructions: Vec<Instruction> = Vec::new();
                get_iterator_instructions.extend(get_number(iterator_pointer));
                let get_iterator_instructions_length: u64 = get_iterator_instructions.iter().map(|i| i.len()).sum();

                let mut get_steps_instructions: Vec<Instruction> = Vec::new();
                get_steps_instructions.extend(get_number(steps_pointer));
                let get_steps_instructions_length: u64 = get_steps_instructions.iter().map(|i| i.len()).sum();

                for_instructions.extend(get_number(steps_pointer));
                for_instructions.push(Instruction::Swp(D));

                for_instructions.extend(get_number(iterator_pointer));
                for_instructions.push(Instruction::Swp(E));

                //Counting steps, once at the beginning = vTo-vFrom + 1
                for_instructions.extend(self.extract_value(valueFrom)?);
                for_instructions.push(Instruction::Swp(B));
                for_instructions.extend(self.extract_value(valueTo)?);
                for_instructions.push(Instruction::Sub(B));
                for_instructions.push(Instruction::Inc(A));

                //Steps value regA stored in p_regD
                for_instructions.push(Instruction::Store(D));
                //iterator i <- valueFrom
                for_instructions.push(Instruction::Swp(B));
                for_instructions.push(Instruction::Store(E));

                //load steps, check cond, decrement, save steps
                for_instructions.extend(get_number(steps_pointer));
                for_instructions.push(Instruction::Swp(D));
                for_instructions.push(Instruction::Load(D));
                for_instructions.push(Instruction::Jzero((sub_instructions_length + get_iterator_instructions_length + 8) as i64));
                for_instructions.push(Instruction::Dec(A));
                for_instructions.push(Instruction::Store(D));


                //iterator is calculated, now i need to do logic, increment, check condition, loop or end

                //logic
                for_instructions.extend(sub_instructions);
                //load iterator, increment
                for_instructions.extend(get_number(iterator_pointer));
                for_instructions.push(Instruction::Swp(E));
                for_instructions.push(Instruction::Load(E));
                for_instructions.push(Instruction::Inc(A));
                for_instructions.push(Instruction::Store(E));
                for_instructions.push(Instruction::Jump(-(sub_instructions_length as i64 + get_iterator_instructions_length as i64
                    + get_steps_instructions_length as i64 + 9)));
                instructions.extend(for_instructions);

                //memory cleanup, iterator is out of scope after 'for' loop
                self.memory.remove(&format!("{}", iterator.0));
                self.memory.remove(&format!("{}@forSteps", iterator.0));
                self.immutable_variables.remove(&format!("{}", iterator.0));
                self.initialisated_variables.remove(&format!("{}", iterator.0));
                Ok(instructions)
            },
            Command::ForDown(iterator, value_from, value_to, commands) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                let mut sub_instructions: VecDeque<Instruction> = VecDeque::new();
                let mut for_instructions: Vec<Instruction> = Vec::new();

                // steps counter
                let steps_pointer: u64 = self.memory_pointer;
                self.memory.insert(format!("{}@forSteps", iterator.0), VariableVariant::Atomic(steps_pointer));
                self.memory_pointer += 1;
                //iterator
                let iterator_pointer: u64 = self.memory_pointer;
                self.memory.insert(format!("{}", iterator.0), VariableVariant::Atomic(iterator_pointer));
                self.memory_pointer += 1;

                self.immutable_variables.insert(format!("{}", iterator.0));
                self.initialisated_variables.insert(format!("{}", iterator.0));

                for command in commands {
                    sub_instructions.extend(self.construct_command(command)?);
                }
                let sub_instructions_length: u64 = sub_instructions.iter().map(|i| i.len()).sum();

                let mut get_iterator_instructions: Vec<Instruction> = Vec::new();
                get_iterator_instructions.extend(get_number(iterator_pointer));
                let get_iterator_instructions_length: u64 = get_iterator_instructions.iter().map(|i| i.len()).sum();

                let mut get_steps_instructions: Vec<Instruction> = Vec::new();
                get_steps_instructions.extend(get_number(steps_pointer));
                let get_steps_instructions_length: u64 = get_steps_instructions.iter().map(|i| i.len()).sum();

                for_instructions.extend(get_number(steps_pointer));
                for_instructions.push(Instruction::Swp(D));

                for_instructions.extend(get_number(iterator_pointer));
                for_instructions.push(Instruction::Swp(E));

                //Counting steps, once at the beginning = vFrom-vTo + 1
                for_instructions.extend(self.extract_value(value_to)?);
                for_instructions.push(Instruction::Swp(B));
                for_instructions.extend(self.extract_value(value_from)?);
                for_instructions.push(Instruction::Store(E)); //iterator i <- valueFrom
                for_instructions.push(Instruction::Sub(B));
                for_instructions.push(Instruction::Inc(A));
                //Steps value regA stored in p_regD
                for_instructions.push(Instruction::Store(D));

                //load steps, check cond, decrement, save steps
                for_instructions.extend(get_number(steps_pointer));
                for_instructions.push(Instruction::Swp(D));
                for_instructions.push(Instruction::Load(D));
                for_instructions.push(Instruction::Jzero((sub_instructions_length + get_iterator_instructions_length + 8) as i64));
                for_instructions.push(Instruction::Dec(A));
                for_instructions.push(Instruction::Store(D));

                //logic
                for_instructions.extend(sub_instructions);
                //load iterator, increment
                for_instructions.extend(get_number(iterator_pointer));
                for_instructions.push(Instruction::Swp(E));
                for_instructions.push(Instruction::Load(E));
                for_instructions.push(Instruction::Dec(A));
                for_instructions.push(Instruction::Store(E));
                for_instructions.push(Instruction::Jump(-(sub_instructions_length as i64 + get_iterator_instructions_length as i64
                    + get_steps_instructions_length as i64 + 9)));
                instructions.extend(for_instructions);

                //memory cleanup, iterator is out of scope after 'for' loop
                self.memory.remove(&format!("{}", iterator.0));
                self.memory.remove(&format!("{}@forSteps", iterator.0));
                self.immutable_variables.remove(&format!("{}", iterator.0));
                self.initialisated_variables.remove(&format!("{}", iterator.0));

                Ok(instructions)
            },
            Command::ProcCall((procedure_id, arguments)) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                let ids: Vec<String> = arguments.iter().map(|arg| arg.0.clone()).collect();
                for id in ids {
                    if  (&id).contains(&format!("@{}", procedure_id.0)) {
                        return Err(CompilerError::RecursiveProcedureCall(procedure_id.0, procedure_id.1));
                    }
                }

                let builder = self.procedures.clone().get(&procedure_id.0).ok_or(CompilerError::UndeclaredProcedure(procedure_id.0.clone(), procedure_id.1))?.clone();
                if builder.declared_arguments.len() != arguments.len() {
                    return Err(CompilerError::WrongNumberOfArguments(procedure_id.0.clone(), procedure_id.1));
                }
                if let Some(declarations) = &builder.declarations {
                    for declaration in declarations {
                        match declaration {
                            DeclarationVariant::Base(id) => {
                                self.memory.insert(format!("{}@{}", id.0, procedure_id.0), VariableVariant::Atomic(self.memory_pointer));
                                self.memory_pointer += 1;
                            },
                            DeclarationVariant::NumIndexed(id, start, stop) => {
                                let size: u64 = stop - start + 1;
                                self.memory.insert(format!("{}@{}", id.0, procedure_id.0), VariableVariant::Table(self.memory_pointer, size, *start, *stop));
                                self.memory_pointer += size;
                            },
                        }
                    }
                }

                for (argument, declared_argument) in arguments.iter().zip(&builder.declared_arguments) {
                    if let Some(declarations) = &builder.declarations{
                        for declaration in declarations {
                            let id = match declaration {
                                DeclarationVariant::Base(id) => id,
                                DeclarationVariant::NumIndexed(id, _, _) => id,
                            };
                            let arg_id = match declared_argument {
                                ArgumentsDeclarationVariant::Base(id) => id,
                                ArgumentsDeclarationVariant::Table(id) => id,
                                ArgumentsDeclarationVariant::Immutable(id) => id,
                                ArgumentsDeclarationVariant::Open(id) => id,
                            };
                            if id.0 == arg_id.0 {
                                return Err(CompilerError::DuplicateVariableDeclaration(id.0.clone(), id.1));
                            }
                        }
                    }
                    let pointee = self.memory.get(argument.0.as_str()).unwrap();
                    let is_currently_initialised = self.initialisated_variables.contains(&argument.0);
                    let is_currently_immutable = self.immutable_variables.contains(&argument.0);
                    match declared_argument {
                        ArgumentsDeclarationVariant::Base(id) => {
                            return Err(CompilerError::WrongArgumentType(id.0.clone(), id.1));
                            match pointee {
                                VariableVariant::Atomic(pointer) => {
                                    self.initialisated_variables.insert(argument.0.clone());
                                    self.memory.insert(format!("{}@{}", id.0, procedure_id.0), VariableVariant::Atomic(*pointer));
                                    self.initialisated_variables.insert(format!("{}@{}", id.0, procedure_id.0));
                                },
                                VariableVariant::Table(_, _, _, _) => return Err(CompilerError::WrongArgumentType(id.0.clone(), id.1)),
                            }
                        },
                        ArgumentsDeclarationVariant::Table(id) => {
                            match pointee {
                                VariableVariant::Atomic(_) => return Err(CompilerError::WrongArgumentType(id.0.clone(), id.1)),
                                VariableVariant::Table(mem, size, start, stop) => {
                                    self.initialisated_variables.insert(argument.0.clone());
                                    self.memory.insert(format!("{}@{}", id.0, procedure_id.0), VariableVariant::Table(*mem, *size, *start, *stop));
                                    self.initialisated_variables.insert(format!("{}@{}", id.0, procedure_id.0));
                                },
                            }
                        },
                        ArgumentsDeclarationVariant::Immutable(id) => {
                            if !is_currently_initialised {
                                return Err(CompilerError::UndeclaredVariable(argument.0.clone(), id.1));
                            }
                            match pointee {
                                VariableVariant::Atomic(pointer) => {
                                    self.initialisated_variables.insert(argument.0.clone());
                                    self.memory.insert(format!("{}@{}", id.0, procedure_id.0), VariableVariant::Atomic(*pointer));
                                    self.initialisated_variables.insert(format!("{}@{}", id.0, procedure_id.0));
                                    self.immutable_variables.insert(format!("{}@{}", id.0, procedure_id.0));
                                },
                                VariableVariant::Table(_, _, _, _) => return Err(CompilerError::WrongArgumentType(id.0.clone(), id.1)),
                            }
                        },
                        ArgumentsDeclarationVariant::Open(id) => {
                            if is_currently_immutable {
                                return Err(CompilerError::ModifyingImmutableVariable(argument.0.clone(), id.1));
                            }
                            match pointee {
                                VariableVariant::Atomic(pointer) => {
                                    self.initialisated_variables.insert(argument.0.clone());
                                    self.memory.insert(format!("{}@{}", id.0, procedure_id.0), VariableVariant::Atomic(*pointer));
                                },
                                VariableVariant::Table(_, _, _, _) => return Err(CompilerError::WrongArgumentType(id.0.clone(), id.1)),
                            }
                        },
                    }
                }
                for command in &builder.commands {
                    instructions.extend(self.construct_command(command.clone())?);
                }
                Ok(instructions)
            }
            Command::Read(identifier) => {
                let id = match identifier.clone() {
                    Identifier::Base(id) => id,
                    Identifier::NumIndexed(id, _) => id,
                    Identifier::PidIndexed(id, _) => id,
                };
                self.check_if_immutable(identifier.clone())?;
                self.initialisated_variables.insert(id.0.clone());
                let mut instructions: Vec<Instruction> = Vec::new();
                instructions.extend(self.get_pointer_from_identifier(identifier)?);
                instructions.push(Instruction::Swp(G)); //TODO mod
                instructions.push(Instruction::Read);
                instructions.push(Instruction::Store(G));
                Ok(instructions)
            }
            Command::Write(value) => {
                let mut instructions: Vec<Instruction> = self.extract_value(value)?;
                instructions.push(Instruction::Write);
                Ok(instructions)
            }
        }
    }
    fn construct_expression(&self, expression: Expression) -> Result<Vec<Instruction>, CompilerError> {
        match expression {
            Expression::Val(value) => {
                self.check_if_initialised(value.clone());
                self.extract_value(value)
            },
            Expression::Add(value_0, value_1) => {
                self.check_if_initialised(value_0.clone());
                let mut instructions = self.extract_value(value_0)?;
                instructions.push(Instruction::Swp(B));
                self.check_if_initialised(value_1.clone());
                instructions.extend(self.extract_value(value_1)?);
                instructions.push(Instruction::Add(B));
                Ok(instructions)
            }
            Expression::Substract(value_0, value_1) => {
                self.check_if_initialised(value_1.clone());
                let mut instructions = self.extract_value(value_1)?;
                instructions.push(Instruction::Swp(B));
                self.check_if_initialised(value_0.clone());
                instructions.extend(self.extract_value(value_0)?);
                instructions.push(Instruction::Sub(B));
                Ok(instructions)
            }
            Expression::Multiply(value_0, value_1) => {
                self.check_if_initialised(value_0.clone());
                let mut instructions = self.extract_value(value_0)?;
                instructions.push(Instruction::Swp(B));
                self.check_if_initialised(value_1.clone());
                instructions.extend(self.extract_value(value_1)?);
                instructions.push(Instruction::Swp(C));
                instructions.push(Instruction::Mul);
                Ok(instructions)
            }
            Expression::Divide(value_0, value_1) => {
                self.check_if_initialised(value_0.clone());
                self.check_if_initialised(value_1.clone());
                let mut instructions = self.extract_value(value_0)?;
                instructions.push(Instruction::Swp(B));
                instructions.extend(self.extract_value(value_1)?);
                instructions.push(Instruction::Swp(C));
                instructions.push(Instruction::Div);
                Ok(instructions)
            }
            Expression::Modulo(value_0, value_1) => {
                self.check_if_initialised(value_0.clone());
                self.check_if_initialised(value_1.clone());
                let mut instructions = self.extract_value(value_0)?;
                instructions.push(Instruction::Swp(B));
                instructions.extend(self.extract_value(value_1)?);
                instructions.push(Instruction::Swp(C));
                instructions.push(Instruction::Mod);
                Ok(instructions)
            }
        }
    }
    /// Val in A reg
    fn extract_value(&self, value: Value) -> Result<Vec<Instruction>, CompilerError> {
        match value {
            Value::Num(num) => Ok(get_number(num)),
            Value::Id(identifier) => {
                let mut sub_instructions = self.get_pointer_from_identifier(identifier)?;
                sub_instructions.push(Instruction::Load(A));
                Ok(sub_instructions)
            }
        }
    }
    /// Pointer to id in A reg
    fn get_pointer_from_identifier(&self, identifier: Identifier) -> Result<Vec<Instruction>, CompilerError>{
        match identifier {
            Identifier::Base(id) => {
                let variable = self.memory.get(&id.0).ok_or(CompilerError::UndeclaredVariable(id.0.clone(), id.1))?;
                match variable {
                    VariableVariant::Atomic(pointer) => Ok(get_number(*pointer)),
                    VariableVariant::Table(_, _, _, _) => Err(CompilerError::IncorrectUseOfVariable(id.0, id.1)),
                }
            },
            Identifier::NumIndexed(id, num) => {
                let variable = self.memory.get(&id.0).ok_or(CompilerError::UndeclaredVariable(id.0.clone(), id.1))?;
                let (pointer, size, start, stop) = match variable {
                    VariableVariant::Atomic(_) => {
                        return Err(CompilerError::IncorrectUseOfVariable(id.0, id.1));
                    }
                    VariableVariant::Table(pointer, size, start, stop) => (*pointer, *size, *start, *stop),
                };
                if num > stop {
                    return Err(CompilerError::IndexOutOfBounds(id.0, id.1));
                }
                if num < start {
                    return Err(CompilerError::IndexOutOfBounds(id.0, id.1));
                }
                Ok(get_number(pointer + num - start))//wazne
            }
            Identifier::PidIndexed(id, index_id) => {
                let mut instructions: Vec<Instruction> = Vec::new();
                if !self.initialisated_variables.contains(&index_id.0) {
                    let id_for_warning = index_id.0.split('@').next().unwrap().to_string();
                    println!("Warning: Variable {} used before initialisation", id_for_warning)
                }
                let variable = self.memory.get(&index_id.0).ok_or(CompilerError::UndeclaredVariable(index_id.0.clone(), index_id.1))?;
                match variable {
                    VariableVariant::Atomic(pointer) => instructions.extend(get_number(*pointer)),
                    VariableVariant::Table(_, _, _ ,_) => {
                        return Err(CompilerError::ArrayUsedAsIndex(id.0, id.1));
                    }
                };
                instructions.push(Instruction::Load(A));
                instructions.push(Instruction::Swp(H));
                match self.memory.get(&id.0).unwrap() {
                    VariableVariant::Atomic(_) => {
                        return Err(CompilerError::IncorrectUseOfVariable(id.0, id.1));
                    }
                    VariableVariant::Table(pointer, _, _start, _stop) => {
                        instructions.extend(get_number(*pointer));
                    }
                }
                instructions.push(Instruction::Add(H));
                Ok(instructions)
            }
        }
    }
    fn check_if_initialised(&self, value: Value) {
        match value {
            Value::Num(_) => {},
            Value::Id(identifier) => {
                let id = match identifier.clone() {
                    Identifier::Base(id) => id,
                    Identifier::NumIndexed(id, _) => id,
                    Identifier::PidIndexed(id, _) => id,
                };
                if !self.initialisated_variables.contains(&id.0) {
                    let id_for_warning = id.0.split('@').next().unwrap().to_string();
                    println!("Warning: Variable {} used before initialisation", id_for_warning)
                }
            },
        }
    }

    fn check_if_immutable(&self, identifier: Identifier) -> Result<Vec<Instruction>, CompilerError> {
            let id = match identifier.clone() {
                Identifier::Base(id) => id,
                Identifier::NumIndexed(id, _) => id,
                Identifier::PidIndexed(id, _) => id,
            };

            if self.immutable_variables.contains(&id.0) {
                let id_for_warning = id.0.split('@').next().unwrap().to_string();
                println!("Warning: Variable {} changed but is immutable", id_for_warning);
                return Err(CompilerError::ModifyingImmutableVariable(id.0, id.1));
            }
        Ok(vec![])
        }
    }

/// Num in A reg
fn get_number(mut num: u64) -> Vec<Instruction> {
    let mut instructions: Vec<Instruction> = Vec::new();
    instructions.push(Instruction::Rst(A));
    if num != 0 {
        instructions.push(Instruction::Inc(A));
        let mut sub_instructions: Vec<Instruction> = Vec::new();
        while num != 1 {
            if num % 2 == 1 {
                sub_instructions.push(Instruction::Inc(A));
                num -= 1;
            } else {
                sub_instructions.push(Instruction::Shl(A));
                num /= 2;
            }
        }
        sub_instructions.reverse();
        instructions.extend(sub_instructions);
    }
    instructions
}